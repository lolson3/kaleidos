pub mod card;
pub mod context;
pub mod history;
pub mod identity;
pub mod index;
pub mod links;
pub mod relationships;

use cap_std::fs::{Dir, Metadata};
use serde::Serialize;
use std::io::{Read, Write};
use std::path::Path;

type Result<T> = std::result::Result<T, &'static str>;
const LIMIT: u64 = 4 * 1024 * 1024;

#[derive(Default)]
pub struct Change {
    pub expected_node: Option<uuid::Uuid>,
    pub restored_from: Option<String>,
}

#[derive(Serialize)]
pub struct Entry {
    name: String,
    folder: bool,
}

#[derive(Serialize)]
pub struct Listing {
    session: u32,
    name: String,
    entries: Vec<Entry>,
}

#[derive(Default)]
pub struct Vault {
    #[cfg(test)]
    after_stage: Option<Box<dyn Fn() + Send>>,
    session: u32,
    root: Option<Dir>,
    scan: Option<(String, std::sync::Arc<std::sync::atomic::AtomicBool>)>,
}

fn linked(meta: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use cap_std::fs::MetadataExt;
        const REPARSE_POINT: u32 = 0x400;
        meta.file_attributes() & REPARSE_POINT != 0
    }
    #[cfg(not(windows))]
    meta.is_symlink()
}

fn markdown(name: &str) -> bool {
    Path::new(name)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
}

fn validate_component(name: &str) -> Result<()> {
    if name.is_empty() || name.ends_with(['.', ' ']) || name.contains(['/', '\\', ':', '\0']) {
        return Err("Invalid vault entry.");
    }
    Ok(())
}

fn inspect(dir: &Dir, name: &str) -> Result<Metadata> {
    validate_component(name)?;
    let meta = dir
        .symlink_metadata(name)
        .map_err(|_| "Entry unavailable. Refresh the folder.")?;
    if linked(&meta) {
        return Err("Linked entries are unavailable.");
    }
    Ok(meta)
}

fn entries(dir: &Dir) -> Result<Vec<Entry>> {
    let mut items = Vec::new();
    for item in dir.entries().map_err(|_| "Cannot browse this folder.")? {
        let item = item.map_err(|_| "Cannot list folder contents.")?;
        let Ok(name) = item.file_name().into_string() else {
            continue;
        };
        if name.eq_ignore_ascii_case(".kaleidos") {
            continue;
        }
        let Ok(meta) = inspect(dir, &name) else {
            continue;
        };
        if meta.is_dir() || (meta.is_file() && markdown(&name)) {
            items.push(Entry {
                name,
                folder: meta.is_dir(),
            });
        }
    }
    items.sort_by_cached_key(|item| (!item.folder, item.name.to_lowercase()));
    Ok(items)
}

impl Vault {
    pub fn open(&mut self, path: &Path) -> Result<Listing> {
        let root = Dir::open_ambient_dir(path, cap_std::ambient_authority())
            .map_err(|_| "Cannot open the selected folder.")?;
        let entries = entries(&root)?;
        let name = path
            .file_name()
            .unwrap_or(path.as_os_str())
            .to_string_lossy()
            .into_owned();
        self.close();
        self.session += 1;
        self.root = Some(root);
        Ok(Listing {
            session: self.session,
            name,
            entries,
        })
    }

    pub fn close(&mut self) {
        self.stop_scan();
        self.root = None;
    }

    fn directory(&self, session: u32, folders: &[String]) -> Result<Dir> {
        if self.session != session {
            return Err("Vault changed. Open it again.");
        }
        let mut dir = self
            .root
            .as_ref()
            .ok_or("No vault open.")?
            .try_clone()
            .map_err(|_| "Cannot access vault.")?;
        for name in folders {
            if name.eq_ignore_ascii_case(".kaleidos") {
                return Err("Reserved vault metadata.");
            }
            if !inspect(&dir, name)?.is_dir() {
                return Err("Expected a folder.");
            }
            dir = dir.open_dir(name).map_err(|_| "Cannot open folder.")?;
        }
        Ok(dir)
    }

    pub fn list(&self, session: u32, folders: &[String]) -> Result<Vec<Entry>> {
        entries(&self.directory(session, folders)?)
    }

    pub fn read(&self, session: u32, folders: &[String], name: &str) -> Result<String> {
        let dir = self.directory(session, folders)?;
        Self::read_from(&dir, name)
    }

    fn read_from(dir: &Dir, name: &str) -> Result<String> {
        if !markdown(name) || !inspect(dir, name)?.is_file() {
            return Err("Choose a Markdown file.");
        }
        let file = dir.open(name).map_err(|_| "Cannot open note.")?;
        let mut bytes = Vec::new();
        file.take(LIMIT + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| "Cannot read note.")?;
        if bytes.len() as u64 > LIMIT {
            return Err("This note exceeds the 4 MiB preview limit.");
        }
        String::from_utf8(bytes).map_err(|_| "This note is not UTF-8.")
    }

    pub fn save(
        &self,
        session: u32,
        folders: &[String],
        name: &str,
        original: Option<&str>,
        text: &str,
    ) -> Result<bool> {
        self.save_change(session, folders, name, original, text, Change::default())
    }

    pub fn save_change(
        &self,
        session: u32,
        folders: &[String],
        name: &str,
        original: Option<&str>,
        text: &str,
        change: Change,
    ) -> Result<bool> {
        use cap_std::fs::OpenOptions;
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);

        validate_component(name)?;
        let stem = name
            .split('.')
            .next()
            .unwrap_or_default()
            .trim()
            .to_ascii_uppercase();
        if !markdown(name)
            || name.trim_start() != name
            || name.contains(['<', '>', '"', '|', '?', '*'])
            || name.chars().any(char::is_control)
            || matches!(
                stem.as_str(),
                "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
            )
            || ["COM", "LPT"].iter().any(|prefix| {
                stem.strip_prefix(prefix)
                    .is_some_and(|n| n.chars().count() == 1 && n.chars().all(char::is_numeric))
            })
        {
            return Err("Choose a valid Markdown filename ending in .md.");
        }
        if text.len() as u64 > LIMIT {
            return Err("Notes must be 4 MiB or smaller.");
        }
        let dir = self.directory(session, folders)?;
        const STALE: &str = "The note changed or disappeared. Save a copy to keep your draft.";
        if let Some(base) = original {
            if Self::read_from(&dir, name).as_deref() != Ok(base) {
                return Err(STALE);
            }
        } else if dir.symlink_metadata(name).is_ok() {
            return Err("A note with this name already exists.");
        }
        let temp = format!(
            ".kaleidos-{}-{}.tmp",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        );
        let mut file = dir
            .open_with(&temp, OpenOptions::new().write(true).create_new(true))
            .map_err(|_| "Cannot stage the note. Check folder permissions.")?;
        let mut pending = None;
        let result = (|| {
            file.write_all(text.as_bytes())
                .and_then(|_| file.sync_all())
                .map_err(|_| "Cannot write the draft. Check available space.")?;
            drop(file);
            let path = folders
                .iter()
                .map(String::as_str)
                .chain([name])
                .collect::<Vec<_>>()
                .join("/");
            let identity = self.prepare_identity(session, &path, &dir, &temp)?;
            let node_id = identity.as_ref().map(|u| u.id);
            if change.expected_node.is_some() && change.expected_node != node_id {
                return Err(
                    "The original node has moved. Reopen its tab or save a copy of your draft.",
                );
            }
            pending =
                Some(self.prepare(session, path, original, text, change.restored_from, node_id)?);
            #[cfg(test)]
            if let Some(replace) = &self.after_stage {
                replace();
            }
            if let Some(base) = original {
                if let Some(update) = &identity {
                    update.verify(self, session)?;
                }
                if Self::read_from(&dir, name).as_deref() != Ok(base) {
                    return Err(STALE);
                }
                dir.rename(&temp, &dir, name)
                    .map_err(|_| "Cannot replace this note. Check permissions or save a copy.")
            } else {
                // Linking publishes the complete file only if the destination is absent.
                dir.hard_link(&temp, &dir, name)
                    .map_err(|err| match err.kind() {
                        std::io::ErrorKind::AlreadyExists => {
                            "A note with this name already exists."
                        }
                        _ => {
                            "Cannot create note. Check the name, permissions and hard link support."
                        }
                    })
            }?;
            if let Some(update) = identity {
                if update.finish().is_err() {
                    if let Some(record) = pending.take() {
                        record.finish(true);
                    }
                    return Ok(());
                }
            }
            Ok(())
        })();
        if original.is_none() || result.is_err() {
            let _ = dir.remove_file(&temp);
        }
        let confirmed = pending.is_some_and(|record| record.finish(result.is_ok()));
        result.map(|_| confirmed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn external_replacement_during_save_wins() {
        let root = tempdir().unwrap();
        let mut vault = Vault::default();
        let id = vault.open(root.path()).unwrap().session;
        vault.save(id, &[], "A.md", None, "base").unwrap();
        let other = root.path().join("replacement");
        let path = root.path().join("A.md");
        fs::write(&other, "external").unwrap();
        vault.after_stage = Some(Box::new(move || fs::rename(&other, &path).unwrap()));
        assert!(vault.save(id, &[], "A.md", Some("base"), "draft").is_err());
        assert_eq!(vault.read(id, &[], "A.md").unwrap(), "external");
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 2); // Note and history
    }

    #[test]
    fn browse_and_read_without_changes() {
        let root = tempdir().unwrap();
        let sub = root.path().join("Notes");
        fs::create_dir(&sub).unwrap();
        fs::write(root.path().join("ignore.txt"), "private").unwrap();
        fs::write(root.path().join("A.md"), "").unwrap();
        let file = sub.join("Résumé.MD");
        fs::write(&file, "# Café").unwrap();
        let mut vault = Vault::default();
        let listing = vault.open(root.path()).unwrap();
        let id = listing.session;
        assert_eq!(listing.entries.len(), 2);
        assert!(listing.entries[0].folder);
        let folders = ["Notes".to_string()];
        assert_eq!(vault.list(id, &folders).unwrap()[0].name, "Résumé.MD");
        assert_eq!(vault.read(id, &folders, "Résumé.MD").unwrap(), "# Café");
        assert_eq!(fs::read_to_string(&file).unwrap(), "# Café");
        fs::remove_file(file).unwrap();
        assert!(vault.read(id, &folders, "Résumé.MD").is_err());
        assert!(vault.list(id, &folders).unwrap().is_empty());
    }

    #[test]
    fn isolates_sessions_and_rejects_invalid_entries() {
        let first = tempdir().unwrap();
        let second = tempdir().unwrap();
        fs::write(first.path().join("private.txt"), "secret").unwrap();
        fs::write(first.path().join("bad.md"), [255]).unwrap();
        fs::File::create(first.path().join("big.md"))
            .unwrap()
            .set_len(LIMIT + 1)
            .unwrap();
        let mut vault = Vault::default();
        let id = vault.open(first.path()).unwrap().session;
        for name in [
            "private.txt",
            "bad.md",
            "big.md",
            "../x.md",
            r"C:\x.md",
            "x:stream.md",
        ] {
            assert!(vault.read(id, &[], name).is_err());
        }
        assert!(vault.list(id, &["..".into()]).is_err());
        assert!(vault.open(&first.path().join("missing")).is_err());
        assert!(vault.list(id, &[]).is_ok());
        let new = vault.open(second.path()).unwrap().session;
        assert!(vault.list(id, &[]).is_err());
        vault.close();
        assert!(vault.list(new, &[]).is_err());
    }

    #[test]
    fn create_edit_reopen_and_reject_conflicts() {
        let root = tempdir().unwrap();
        fs::create_dir(root.path().join("Notes")).unwrap();
        let path = root.path().join("Notes/Note.md");
        let folders = ["Notes".into()];
        let mut vault = Vault::default();
        let id = vault.open(root.path()).unwrap().session;
        let save = |base, text| vault.save(id, &folders, "Note.md", base, text);
        let base = "\u{feff}---\r\na: b\r\n---\r\n[[Café]]";
        save(None, base).unwrap();
        assert!(save(None, "collision").is_err());
        let edited = format!("{base}\r\nMore");
        save(Some(base), &edited).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), edited);
        fs::write(&path, "external").unwrap();
        assert!(save(Some(&edited), "lost").is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "external");
        fs::remove_file(&path).unwrap();
        assert!(save(Some("external"), "lost").is_err());
        assert_eq!(fs::read_dir(path.parent().unwrap()).unwrap().count(), 0);
        save(None, &edited).unwrap();
        drop(vault);
        let mut reopened = Vault::default();
        let id = reopened.open(root.path()).unwrap().session;
        assert_eq!(reopened.read(id, &folders, "Note.md").unwrap(), edited);
    }

    #[test]
    fn saves_stay_inside_the_active_vault() {
        let root = tempdir().unwrap();
        let mut vault = Vault::default();
        let id = vault.open(root.path()).unwrap().session;
        for name in [
            "../escape.md",
            "a.txt",
            "x:y.md",
            "NUL.md",
            "a/b.md",
            "a.md.",
        ] {
            assert!(vault.save(id, &[], name, None, "bad").is_err());
        }
        assert!(vault.save(id, &["..".into()], "x.md", None, "bad").is_err());
        assert!(vault
            .save(id, &[], "x.md", None, &"x".repeat(LIMIT as usize + 1))
            .is_err());
        vault.open(root.path()).unwrap();
        assert!(vault.save(id, &[], "x.md", None, "bad").is_err());
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 0);
    }

    #[test]
    fn excludes_linked_directory() {
        let root = tempdir().unwrap();
        let outside = tempdir().unwrap();
        let link = root.path().join("linked");
        fs::write(outside.path().join("secret.md"), "outside").unwrap();
        #[cfg(windows)]
        junction::create(outside.path(), &link).unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(outside.path(), &link).unwrap();
        let mut vault = Vault::default();
        let listing = vault.open(root.path()).unwrap();
        assert!(listing.entries.is_empty());
        assert!(vault
            .start_scan(listing.session, "test".into())
            .unwrap()
            .build()
            .unwrap()
            .nodes
            .is_empty());
        assert!(vault
            .save(
                listing.session,
                &["linked".into()],
                "secret.md",
                Some("outside"),
                "bad"
            )
            .is_err());
        assert_eq!(
            fs::read_to_string(outside.path().join("secret.md")).unwrap(),
            "outside"
        );
        assert!(vault
            .read(listing.session, &["linked".into()], "secret.md")
            .is_err());
    }
}
