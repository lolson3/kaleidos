use super::{history::storage, identity, Dir, Result, Vault};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    io::ErrorKind,
    time::{SystemTime, UNIX_EPOCH},
};
use uuid::Uuid;

const FILE: &str = "relationships.json";
const LIMIT: u64 = 8 * 1024 * 1024;
const INVALID: &str = "Cannot verify .kaleidos/relationships.json. Check the vault backup.";
const STALE: &str = "The graph changed. Rebuild and review the relationship again.";
const WRITE: &str = "Cannot publish this relationship. Check permissions and available space.";

#[derive(Debug, Clone, Copy, Hash, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Predicate {
    Requires,
    DependsOn,
    Constrains,
    Contains,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
enum Actor {
    Human,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Revision {
    id: Uuid,
    timestamp: u64,
    actor: Actor,
    active: bool,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Edge {
    id: Uuid,
    from: Uuid,
    predicate: Predicate,
    to: Uuid,
    changes: Vec<Revision>,
}

impl Edge {
    fn active(&self) -> bool {
        self.changes.last().is_some_and(|r| r.active)
    }
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Snapshot {
    version: u8,
    vault: Uuid,
    edges: Vec<Edge>,
    // Token for the exact bytes reviewed, never trusted from disk.
    #[serde(default, skip_deserializing, skip_serializing_if = "Option::is_none")]
    revision: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    vault: Uuid,
    revision: Option<String>,
    id: Option<Uuid>,
    from: Uuid,
    from_path: String,
    predicate: Predicate,
    to: Uuid,
    to_path: String,
    active: bool,
}

fn load(meta: &Dir, vault: Uuid) -> Result<Snapshot> {
    match meta.symlink_metadata(FILE) {
        Err(e) if e.kind() == ErrorKind::NotFound => {
            return Ok(Snapshot {
                version: 1,
                vault,
                edges: vec![],
                revision: None,
            })
        }
        Err(_) => return Err(INVALID),
        Ok(_) => {}
    }
    let bytes = storage::read(meta, FILE, LIMIT).map_err(|_| INVALID)?;
    let text = std::str::from_utf8(&bytes).map_err(|_| INVALID)?;
    let mut state: Snapshot = serde_json::from_str(text).map_err(|_| INVALID)?;
    if state.vault != vault || state.version != 1 {
        return Err(INVALID);
    }
    let mut ids = HashSet::new();
    let mut triples = HashSet::new();
    for edge in &state.edges {
        if edge.from.is_nil()
            || edge.to.is_nil()
            || edge.from == edge.to
            || edge.id.is_nil()
            || !ids.insert(edge.id)
            || !triples.insert((edge.from, edge.predicate, edge.to))
            || edge.changes.is_empty()
        {
            return Err(INVALID);
        }
        let mut active = false;
        for change in &edge.changes {
            if change.id.is_nil() || !ids.insert(change.id) || change.active == active {
                return Err(INVALID);
            }
            active = change.active;
        }
    }
    state.revision = Some(storage::content_id(text));
    Ok(state)
}

impl Request {
    fn verify(&self, v: &Vault, session: u32) -> Result<()> {
        let map = v.identities(session)?.ok_or(STALE)?;
        if map.vault != self.vault || self.from == self.to {
            return Err(STALE);
        }
        for (id, path) in [(self.from, &self.from_path), (self.to, &self.to_path)] {
            let binding = map.at(path).ok_or(STALE)?;
            if binding.id != id || binding.path != *path || !binding.verified(v, session) {
                return Err(STALE);
            }
        }
        Ok(())
    }
}

impl Vault {
    fn relationship_dir(&self, session: u32) -> Result<Dir> {
        storage::child(&self.directory(session, &[])?, ".kaleidos", false)?.ok_or(STALE)
    }

    pub(super) fn relationships(&self, session: u32, vault: Uuid) -> Result<Snapshot> {
        load(&self.relationship_dir(session)?, vault)
    }

    pub fn change_relationship(&self, session: u32, request: Request) -> Result<Snapshot> {
        let meta = self.relationship_dir(session)?;
        let _guard = identity::lock(&meta)?;
        request.verify(self, session)?;
        let mut state = load(&meta, request.vault)?;
        if request.revision != state.revision {
            return Err(STALE);
        }
        let revision = Revision {
            id: Uuid::new_v4(),
            actor: Actor::Human,
            active: request.active,
            timestamp: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_err(|_| WRITE)?
                .as_millis() as u64,
        };
        let existing = state.edges.iter_mut().find(|e| {
            e.from == request.from && e.to == request.to && e.predicate == request.predicate
        });
        match existing {
            Some(edge) if Some(edge.id) == request.id && edge.active() != request.active => {
                edge.changes.push(revision)
            }
            None if request.active && request.id.is_none() => state.edges.push(Edge {
                id: Uuid::new_v4(),
                from: request.from,
                to: request.to,
                predicate: request.predicate,
                changes: vec![revision],
            }),
            _ => return Err("Relationship already exists or changed. Check the card or rebuild."),
        }

        // Publish current state and reversal evidence together.
        state.revision = None;
        let text = serde_json::to_string_pretty(&state).map_err(|_| WRITE)?;
        if text.len() as u64 > LIMIT {
            return Err("Relationship history exceeds the 8 MiB storage limit.");
        }
        let temp = format!("relationships-{}.tmp", Uuid::new_v4());
        storage::write_new(&meta, &temp, text.as_bytes()).map_err(|_| WRITE)?;
        let result = (|| {
            request.verify(self, session)?;
            if load(&meta, request.vault)?.revision != request.revision {
                return Err(STALE);
            }
            meta.rename(&temp, &meta, FILE).map_err(|_| WRITE)
        })();
        if result.is_err() {
            let _ = meta.remove_file(&temp);
        }
        result?;
        state.revision = Some(storage::content_id(&text));
        Ok(state)
    }
}
