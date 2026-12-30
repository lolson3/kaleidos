use super::{
    history::{split, storage},
    inspect, Dir, Result, Vault,
};
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, io::ErrorKind};
use uuid::Uuid;

#[cfg(test)]
mod tests;

const FILE: &str = "identity.json";
const MAX: u64 = 8 * 1024 * 1024;
const INVALID: &str = "Cannot verify .kaleidos/identity.json. Check the vault metadata.";
const STALE: &str = "The note or its identity changed. Reopen Node ID and review again.";
const CONFLICT: &str = "This binding needs review. Open Node ID to reconnect the note.";

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct Binding {
    pub id: Uuid,
    pub path: String,
    evidence: String,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub(super) struct Map {
    version: u8,
    pub vault: Uuid,
    revision: Uuid,
    #[serde(default)]
    retired_paths: std::collections::BTreeSet<String>,
    pub nodes: Vec<Binding>,
}

#[derive(Serialize)]
pub struct Status {
    vault: Option<Uuid>,
    revision: Option<Uuid>,
    evidence: String,
    current: Option<Uuid>,
    unresolved: Vec<Binding>,
}

#[derive(Deserialize)]
pub struct Assignment {
    revision: Option<Uuid>,
    evidence: String,
    reconnect: Option<Uuid>,
}

fn evidence(dir: &Dir, name: &str) -> Result<String> {
    if !inspect(dir, name)?.is_file() {
        return Err(CONFLICT);
    }
    let file = dir.open(name).map_err(|_| CONFLICT)?.into_std();
    #[cfg(windows)]
    {
        let info = winapi_util::file::information(&file).map_err(|_| CONFLICT)?;
        if info.number_of_links() != 1 || info.file_index() == 0 {
            return Err(CONFLICT);
        }
        Ok(format!(
            "win:{}:{}",
            info.volume_serial_number(),
            info.file_index()
        ))
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let meta = file.metadata().map_err(|_| CONFLICT)?;
        if meta.nlink() != 1 {
            return Err(CONFLICT);
        }
        Ok(format!("unix:{}:{}", meta.dev(), meta.ino()))
    }
}

impl Map {
    fn load(meta: &Dir) -> Result<Option<Self>> {
        match meta.symlink_metadata(FILE) {
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            Err(_) => return Err(INVALID),
            Ok(_) => {}
        }
        let bytes = storage::read(meta, FILE, MAX).map_err(|_| INVALID)?;
        let map: Self = serde_json::from_slice(&bytes).map_err(|_| INVALID)?;
        let mut paths = HashSet::new();
        let mut ids = HashSet::new();
        let mut keys = HashSet::new();
        if map.version != 1 || map.vault.is_nil() || map.revision.is_nil() {
            return Err(INVALID);
        }
        for path in &map.retired_paths {
            split(path).map_err(|_| INVALID)?;
        }
        for b in &map.nodes {
            split(&b.path).map_err(|_| INVALID)?;
            if b.id.is_nil()
                || b.evidence.is_empty()
                || !paths.insert(b.path.to_lowercase())
                || !ids.insert(b.id)
                || !keys.insert(&b.evidence)
            {
                return Err(INVALID);
            }
        }
        Ok(Some(map))
    }

    pub fn at(&self, path: &str) -> Option<&Binding> {
        let key = path.to_lowercase();
        self.nodes.iter().find(|b| b.path.to_lowercase() == key)
    }

    pub fn retired(&self, path: &str) -> bool {
        self.retired_paths.contains(&path.to_lowercase())
    }

    fn publish(&mut self, meta: &Dir) -> Result<()> {
        self.revision = Uuid::new_v4();
        let bytes = serde_json::to_vec_pretty(self).map_err(|_| INVALID)?;
        if bytes.len() as u64 > MAX {
            return Err(INVALID);
        }
        let tmp = format!("{}.tmp", self.revision);
        storage::write_new(meta, &tmp, &bytes).map_err(|_| INVALID)?;
        meta.rename(&tmp, meta, FILE).map_err(|_| {
            let _ = meta.remove_file(&tmp);
            INVALID
        })
    }
}

impl Binding {
    pub fn verified(&self, v: &Vault, session: u32) -> bool {
        v.file_key(session, &self.path)
            .is_ok_and(|key| key == self.evidence)
    }
}

// Serialize cooperating writers across windows. The OS releases this lock on exit.
pub(super) fn lock(meta: &Dir) -> Result<std::fs::File> {
    let name = "identity.lock";
    if meta.symlink_metadata(name).is_ok() {
        inspect(meta, name)?;
    }
    let file = meta
        .open_with(
            name,
            cap_std::fs::OpenOptions::new().write(true).create(true),
        )
        .map_err(|_| INVALID)?
        .into_std();
    file.try_lock()
        .map_err(|_| "Another window is updating vault metadata. Try again.")?;
    Ok(file)
}

pub(super) struct Update {
    _lock: std::fs::File,
    meta: Dir,
    map: Map,
    pub id: Uuid,
}

impl Update {
    pub fn verify(&self, v: &Vault, session: u32) -> Result<()> {
        let map = Map::load(&self.meta)?.ok_or(STALE)?;
        if map.revision != self.map.revision
            || !map
                .nodes
                .iter()
                .any(|b| b.id == self.id && b.verified(v, session))
        {
            return Err(STALE);
        }
        Ok(())
    }

    pub fn finish(mut self) -> Result<()> {
        self.map.publish(&self.meta)
    }
}

#[derive(Serialize)]
#[serde(untagged)]
pub enum Document {
    Plain(String),
    Tracked { text: String, node_id: Uuid },
}

impl Vault {
    pub fn resolve_node(&self, session: u32, id: Uuid) -> Result<String> {
        self.identities(session)?
            .and_then(|map| map.nodes.into_iter().find(|b| b.id == id))
            .filter(|b| b.verified(self, session))
            .map(|b| b.path)
            .ok_or("Node disconnected. Open the intended file and reconnect it in Node ID.")
    }

    pub fn check_node(&self, session: u32, folders: &[String], name: &str, id: Uuid) -> Result<()> {
        if self.resolve_node(session, id)? != note_path(folders, name) {
            return Err("This node moved. Reopen its tab or save a copy of your draft.");
        }
        Ok(())
    }

    pub fn document(
        &self,
        session: u32,
        folders: &[String],
        name: &str,
        expected: Option<Uuid>,
    ) -> Result<Document> {
        if let Some(id) = expected {
            self.check_node(session, folders, name, id)?;
        }
        let text = self.read(session, folders, name)?;
        let path = note_path(folders, name);
        // Continue to allow explicit file browsing for manual repair.
        let map = self.identities(session).ok().flatten();
        let id = map
            .as_ref()
            .and_then(|m| m.at(&path))
            .filter(|b| b.verified(self, session))
            .map(|b| b.id);
        if expected.is_some() && id != expected {
            return Err(CONFLICT);
        }
        Ok(match id {
            Some(node_id) => Document::Tracked { text, node_id },
            None => Document::Plain(text),
        })
    }

    pub(super) fn identities(&self, session: u32) -> Result<Option<Map>> {
        let root = self.directory(session, &[])?;
        let Some(meta) = storage::child(&root, ".kaleidos", false)? else {
            return Ok(None);
        };
        Map::load(&meta)
    }

    fn file_key(&self, session: u32, path: &str) -> Result<String> {
        let (folders, name) = split(path)?;
        evidence(&self.directory(session, &folders)?, name)
    }

    pub(super) fn prepare_identity(
        &self,
        session: u32,
        path: &str,
        dir: &Dir,
        temp: &str,
    ) -> Result<Option<Update>> {
        let root = self.directory(session, &[])?;
        let Some(meta) = storage::child(&root, ".kaleidos", false)? else {
            return Ok(None);
        };
        let guard = lock(&meta)?;
        let Some(mut map) = Map::load(&meta)? else {
            return Ok(None);
        };
        let Some(binding) = map.at(path) else {
            if map.retired(path) {
                return Err(
                    "This path belonged to a moved node. Assign a new ID before saving here.",
                );
            }
            if let Ok(key) = self.file_key(session, path) {
                if map.nodes.iter().any(|b| b.evidence == key) {
                    return Err(CONFLICT);
                }
            }
            return Ok(None);
        };
        if binding.path != path || !binding.verified(self, session) {
            return Err(CONFLICT);
        }
        let id = binding.id;
        let key = evidence(dir, temp)?;
        if map.nodes.iter().any(|b| b.evidence == key) {
            return Err(CONFLICT);
        }
        map.nodes.iter_mut().find(|b| b.id == id).unwrap().evidence = key;
        Ok(Some(Update {
            _lock: guard,
            meta,
            map,
            id,
        }))
    }

    pub fn node_identity(
        &self,
        session: u32,
        path: &str,
        original: &str,
        assignment: Option<Assignment>,
    ) -> Result<Status> {
        let (folders, name) = split(path)?;
        let key = self.file_key(session, path)?;
        if self.read(session, &folders, name)? != original {
            return Err(STALE);
        }
        let root = self.directory(session, &[])?;
        let meta = storage::child(&root, ".kaleidos", assignment.is_some())?;
        let _guard = if assignment.is_some() {
            Some(lock(meta.as_ref().ok_or(INVALID)?)?)
        } else {
            None
        };
        let mut map = meta.as_ref().map(Map::load).transpose()?.flatten();
        let mut unresolved = Vec::new();
        let mut current = None;
        if let Some(m) = &map {
            for b in &m.nodes {
                if !b.verified(self, session) {
                    unresolved.push(b.clone())
                } else if b.path == path {
                    current = Some(b.id)
                }
            }
        }
        if let Some(change) = assignment {
            if current.is_some()
                || change.revision != map.as_ref().map(|m| m.revision)
                || change.evidence != key
            {
                return Err(STALE);
            }
            let m = map.get_or_insert_with(|| Map {
                version: 1,
                vault: Uuid::new_v4(),
                revision: Uuid::nil(),
                retired_paths: Default::default(),
                nodes: vec![],
            });
            if m.nodes.iter().any(|b| {
                Some(b.id) != change.reconnect
                    && (b.path.to_lowercase() == path.to_lowercase() || b.evidence == key)
            }) {
                return Err(CONFLICT);
            }
            let id = if let Some(id) = change.reconnect {
                let prior = unresolved.iter().find(|b| b.id == id).ok_or(STALE)?;
                if prior.verified(self, session) {
                    return Err(STALE);
                }
                if prior.path != path {
                    m.retired_paths.insert(prior.path.to_lowercase());
                }
                m.nodes.retain(|b| b.id != id);
                unresolved.retain(|b| b.id != id);
                id
            } else {
                Uuid::new_v4()
            };
            if self.file_key(session, path)? != key
                || self.read(session, &folders, name)? != original
            {
                return Err(STALE);
            }
            m.nodes.push(Binding {
                id,
                path: path.into(),
                evidence: key.clone(),
            });
            m.publish(meta.as_ref().ok_or(INVALID)?)?;
            current = Some(id);
        }
        Ok(Status {
            vault: map.as_ref().map(|m| m.vault),
            revision: map.as_ref().map(|m| m.revision),
            evidence: key,
            current,
            unresolved,
        })
    }
}

fn note_path(folders: &[String], name: &str) -> String {
    folders
        .iter()
        .map(String::as_str)
        .chain([name])
        .collect::<Vec<_>>()
        .join("/")
}
