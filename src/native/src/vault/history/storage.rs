use super::super::{inspect, Dir, Result, LIMIT};
use cap_std::fs::OpenOptions;
use sha2::{Digest, Sha256};
use std::io::{ErrorKind, Read, Write};

pub(super) const UNAVAILABLE: &str =
    "Cannot access vault history. Check permissions and available space.";
const MISSING: &str = "This snapshot is unavailable or damaged. No note was changed.";

pub(in crate::vault) fn child(parent: &Dir, name: &str, create: bool) -> Result<Option<Dir>> {
    match parent.symlink_metadata(name) {
        Err(e) if e.kind() == ErrorKind::NotFound => {
            if !create {
                return Ok(None);
            }
            if let Err(error) = parent.create_dir(name) {
                if error.kind() != ErrorKind::AlreadyExists {
                    return Err(UNAVAILABLE);
                }
            }
        }
        Err(_) => return Err(UNAVAILABLE),
        Ok(_) => (),
    }
    if !inspect(parent, name)?.is_dir() {
        return Err(UNAVAILABLE);
    }
    parent.open_dir(name).map(Some).map_err(|_| UNAVAILABLE)
}

pub(in crate::vault) fn read(dir: &Dir, key: &str, limit: u64) -> Result<Vec<u8>> {
    let meta = inspect(dir, key)?;
    if !meta.is_file() || meta.len() > limit {
        return Err(UNAVAILABLE);
    }
    let mut bytes = Vec::new();
    dir.open(key)
        .map_err(|_| UNAVAILABLE)?
        .take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| UNAVAILABLE)?;
    if bytes.len() as u64 > limit {
        return Err(UNAVAILABLE);
    }
    Ok(bytes)
}

pub(in crate::vault) fn write_new(dir: &Dir, key: &str, bytes: &[u8]) -> Result<()> {
    let mut file = dir
        .open_with(key, OpenOptions::new().write(true).create_new(true))
        .map_err(|_| UNAVAILABLE)?;
    let result = file.write_all(bytes).and_then(|_| file.sync_all());
    drop(file);
    if result.is_err() {
        let _ = dir.remove_file(key);
        return Err(UNAVAILABLE);
    }
    Ok(())
}

pub(in crate::vault) fn content_id(text: &str) -> String {
    use std::fmt::Write as _;
    let mut id = String::with_capacity(64);
    for byte in Sha256::digest(text.as_bytes()) {
        write!(id, "{byte:02x}").unwrap();
    }
    id
}

pub(super) fn valid_id(key: &str) -> bool {
    key.len() == 64 && key.bytes().all(|b| b.is_ascii_hexdigit())
}

// A future tiered store can retrieve offloaded bytes here. The journal only
// knows content IDs and remains readable when a provider is unavailable.
pub(super) trait SnapshotStore {
    fn put(&self, key: &str, bytes: &[u8]) -> Result<()>;
    fn get(&self, key: &str) -> Result<Vec<u8>>;
}

pub(super) struct Local(pub Dir);

impl SnapshotStore for Local {
    fn put(&self, key: &str, bytes: &[u8]) -> Result<()> {
        if !valid_id(key) {
            return Err(MISSING);
        }
        match self.0.symlink_metadata(key) {
            Ok(_) => {
                return if self.get(key)? == bytes {
                    Ok(())
                } else {
                    Err(MISSING)
                }
            }
            Err(e) if e.kind() == ErrorKind::NotFound => (),
            Err(_) => return Err(UNAVAILABLE),
        }
        let tmp = format!("{}.{}.tmp", key, std::process::id());
        write_new(&self.0, &tmp, bytes)?;
        if self.0.rename(&tmp, &self.0, key).is_err() {
            let _ = self.0.remove_file(&tmp);
            if self.get(key)? != bytes {
                return Err(MISSING);
            }
        }
        Ok(())
    }

    fn get(&self, key: &str) -> Result<Vec<u8>> {
        if !valid_id(key) {
            return Err(MISSING);
        }
        read(&self.0, key, LIMIT).map_err(|_| MISSING)
    }
}

pub(super) fn load(store: &dyn SnapshotStore, key: &str) -> Result<String> {
    if !valid_id(key) {
        return Err(MISSING);
    }
    let text = String::from_utf8(store.get(key)?).map_err(|_| MISSING)?;
    if text.len() as u64 > LIMIT || content_id(&text) != key {
        return Err(MISSING);
    }
    Ok(text)
}
