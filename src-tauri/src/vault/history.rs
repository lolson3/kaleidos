pub(super) mod storage;
#[cfg(test)]
mod tests;

use super::{markdown, validate_component, Dir, Result, Vault};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::ErrorKind;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use storage::{child, content_id, load, valid_id, Local, SnapshotStore, UNAVAILABLE};

const INVALID: &str = "Invalid history record.";
const STALE: &str = "The file changed after review. Refresh history and review again.";
const MAX_RECORD: u64 = 128 * 1024;

#[derive(Serialize, Deserialize, Debug)]
pub struct Record {
    #[serde(default)]
    node_id: Option<uuid::Uuid>,
    pub(super) id: String,
    timestamp: u64,
    path: String,
    origin: Origin,
    operation: Operation,
    pub(super) before: Option<String>,
    pub(super) after: String,
    restored_from: Option<String>,
    #[serde(skip_deserializing)]
    pending: bool,
    #[serde(skip_deserializing)]
    gap: bool,
}

#[derive(Serialize, Deserialize, Debug)]
enum Origin {
    Human,
}

#[derive(Serialize, Deserialize, Debug)]
enum Operation {
    Create,
    Edit,
    Restore,
}

#[derive(Serialize, Default)]
pub struct Timeline {
    pub(super) records: Vec<Record>,
    damaged: usize,
}

#[derive(Serialize)]
pub struct Detail {
    pub(super) target: Option<String>,
    before: Option<String>,
    after: Option<String>,
    current: Option<String>,
    diff: Option<String>,
}

#[derive(Deserialize)]
pub struct Restore {
    pub(super) id: String,
    pub(super) path: String,
    pub(super) snapshot: String,
    pub(super) expected: Option<String>,
    pub(super) pending: bool,
}

pub(super) fn split(path: &str) -> Result<(Vec<String>, &str)> {
    let mut parts = path.split('/');
    let name = parts.next_back().ok_or(INVALID)?;
    validate_component(name)?;
    if !markdown(name) {
        return Err(INVALID);
    }
    let mut folders = Vec::new();
    for part in parts {
        validate_component(part)?;
        if part.eq_ignore_ascii_case(".kaleidos") {
            return Err(INVALID);
        }
        folders.push(part.to_owned());
    }
    Ok((folders, name))
}

fn record(dir: &Dir, id: &str, pending: bool) -> Result<Record> {
    if id.len() != 40 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(INVALID);
    }
    let ext = if pending { "pending" } else { "json" };
    let bytes = storage::read(dir, &format!("{id}.{ext}"), MAX_RECORD)?;
    let mut row: Record = serde_json::from_slice(&bytes).map_err(|_| INVALID)?;
    if row.id != id || !valid_id(&row.after) || row.before.as_deref().is_some_and(|v| !valid_id(v))
    {
        return Err(INVALID);
    }
    split(&row.path)?;
    row.pending = pending;
    Ok(row)
}

pub(super) struct Pending {
    dir: Dir,
    id: String,
}

impl Pending {
    // Never report a failed note save after the note has already been published.
    // A pending record can be inspected even if finalization was interrupted.
    pub(super) fn finish(self, published: bool) -> bool {
        let file = format!("{}.pending", self.id);
        if published {
            self.dir
                .rename(file, &self.dir, format!("{}.json", self.id))
                .is_ok()
        } else {
            let _ = self.dir.remove_file(file);
            false
        }
    }
}

fn snapshots(dir: &Dir, create: bool) -> Result<impl SnapshotStore> {
    Ok(Local(
        child(dir, "objects", create)?.ok_or("History snapshots unavailable.")?,
    ))
}

fn line_diff(before: &str, after: &str) -> Option<String> {
    // Bound line tokenization and DOM output for large or highly fragmented notes.
    if before.len() + after.len() > 1024 * 1024
        || before.lines().chain(after.lines()).take(30001).count() > 30000
    {
        return None;
    }
    let diff = similar::TextDiff::configure()
        .timeout(Duration::from_millis(250))
        .diff_lines(before, after);
    Some(diff.unified_diff().context_radius(3).to_string())
}

impl Vault {
    fn history_dir(&self, session: u32, create: bool) -> Result<Option<Dir>> {
        let root = self.directory(session, &[])?;
        let Some(meta) = child(&root, ".kaleidos", create)? else {
            return Ok(None);
        };
        child(&meta, "history", create)
    }

    pub(super) fn prepare(
        &self,
        session: u32,
        path: String,
        before: Option<&str>,
        after: &str,
        source: Option<String>,
        node_id: Option<uuid::Uuid>,
    ) -> Result<Pending> {
        use std::sync::atomic::{AtomicU32, Ordering};
        static SEQ: AtomicU32 = AtomicU32::new(0);
        let dir = self.history_dir(session, true)?.ok_or(UNAVAILABLE)?;
        let objects = snapshots(&dir, true)?;
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| UNAVAILABLE)?;
        let id = format!(
            "{:024x}{:08x}{:08x}",
            now.as_nanos(),
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        );
        let row = Record {
            node_id,
            id: id.clone(),
            timestamp: now.as_millis() as u64,
            path,
            origin: Origin::Human,
            operation: if source.is_some() {
                Operation::Restore
            } else if before.is_some() {
                Operation::Edit
            } else {
                Operation::Create
            },
            before: before.map(content_id),
            after: content_id(after),
            restored_from: source,
            pending: false,
            gap: false,
        };
        if let (Some(key), Some(text)) = (&row.before, before) {
            objects.put(key, text.as_bytes())?;
        }
        objects.put(&row.after, after.as_bytes())?;
        let bytes = serde_json::to_vec(&row).map_err(|_| INVALID)?;
        if bytes.len() as u64 > MAX_RECORD {
            return Err(INVALID);
        }
        storage::write_new(&dir, &format!("{id}.pending"), &bytes)?;
        Ok(Pending { dir, id })
    }

    pub fn timeline(&self, session: u32, path: Option<&str>) -> Result<Timeline> {
        let mut timeline = Timeline::default();
        let node = if let Some(path) = path {
            let map = self.identities(session)?;
            match map.as_ref().and_then(|m| m.at(path)) {
                Some(b) if b.verified(self, session) => Some(b.id),
                Some(_) => {
                    return Err(
                        "Review the binding in Node ID. Earlier versions remain in Activity.",
                    )
                }
                None if map.as_ref().is_some_and(|m| m.retired(path)) => return Ok(timeline),
                None => None,
            }
        } else {
            None
        };
        let Some(dir) = self.history_dir(session, false)? else {
            return Ok(timeline);
        };
        for item in dir.entries().map_err(|_| UNAVAILABLE)? {
            let filename = item.map_err(|_| UNAVAILABLE)?.file_name();
            let Some((id, ext)) = filename.to_str().and_then(|s| s.rsplit_once('.')) else {
                continue;
            };
            if !matches!(ext, "json" | "pending") {
                continue;
            }
            match record(&dir, id, ext == "pending") {
                Err(_) => timeline.damaged += 1,
                Ok(row)
                    if path.is_none_or(|p| match node {
                        Some(id) => row.node_id == Some(id),
                        None => row.node_id.is_none() && p == row.path,
                    }) =>
                {
                    timeline.records.push(row)
                }
                _ => (),
            }
        }
        timeline.records.sort_by(|a, b| a.id.cmp(&b.id));
        let mut previous = HashMap::new();
        for row in &mut timeline.records {
            if !row.pending {
                if let Some(last) = previous.insert(
                    (row.node_id, row.node_id.is_none().then(|| row.path.clone())),
                    row.after.clone(),
                ) {
                    row.gap = row.before.as_ref() != Some(&last);
                }
            }
        }
        timeline.records.reverse();
        Ok(timeline)
    }

    fn disk(&self, session: u32, path: &str) -> Result<Option<String>> {
        let (folders, name) = split(path)?;
        let dir = self.directory(session, &folders)?;
        match dir.symlink_metadata(name) {
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
            _ => Self::read_from(&dir, name).map(Some),
        }
    }

    fn target(&self, session: u32, row: &Record) -> Result<String> {
        let map = self.identities(session)?;
        let blocked = "Cannot restore to an unverified or different node. Review Node ID.";
        match row.node_id {
            Some(id) => map
                .as_ref()
                .and_then(|m| m.nodes.iter().find(|b| b.id == id))
                .filter(|b| b.verified(self, session))
                .map(|b| b.path.clone())
                .ok_or(blocked),
            None if map
                .as_ref()
                .is_some_and(|m| m.at(&row.path).is_some() || m.retired(&row.path)) =>
            {
                Err(blocked)
            }
            None => Ok(row.path.clone()),
        }
    }

    pub fn revision(&self, session: u32, id: &str, pending: bool) -> Result<Detail> {
        let dir = self.history_dir(session, false)?.ok_or(INVALID)?;
        let row = record(&dir, id, pending)?;
        let objects = snapshots(&dir, false)?;
        // Keep an intact side recoverable if the other object is unavailable.
        let before = row
            .before
            .as_deref()
            .and_then(|key| load(&objects, key).ok());
        let after = load(&objects, &row.after).ok();
        if before.is_none() && after.is_none() {
            return Err("No intact snapshots available for this change.");
        }
        let target = self.target(session, &row).ok();
        let current = target
            .as_deref()
            .map(|path| self.disk(session, path))
            .transpose()?
            .flatten()
            .as_deref()
            .map(content_id);
        let diff = match (before.as_deref(), after.as_deref()) {
            (Some(old), Some(new)) => line_diff(old, new),
            (None, Some(new)) if row.before.is_none() => line_diff("", new),
            _ => None,
        };
        Ok(Detail {
            target,
            before,
            after,
            current,
            diff,
        })
    }

    pub fn restore(&self, session: u32, request: Restore) -> Result<bool> {
        let dir = self.history_dir(session, false)?.ok_or(INVALID)?;
        let row = record(&dir, &request.id, request.pending)?;
        if self.target(session, &row)? != request.path
            || (row.after != request.snapshot && row.before.as_ref() != Some(&request.snapshot))
        {
            return Err(INVALID);
        }
        let original = self.disk(session, &request.path)?;
        if original.as_deref().map(content_id) != request.expected {
            return Err(STALE);
        }
        let text = load(&snapshots(&dir, false)?, &request.snapshot)?;
        if original.as_ref() == Some(&text) {
            return Err("This version is already on disk.");
        }
        let (folders, name) = split(&request.path)?;
        self.save_change(
            session,
            &folders,
            name,
            original.as_deref(),
            &text,
            super::Change {
                expected_node: row.node_id,
                restored_from: Some(request.id),
            },
        )
    }
}
