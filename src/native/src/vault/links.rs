use super::{markdown, validate_component, Entry, Result, Vault};
use serde::Serialize;

#[derive(Serialize)]
pub struct Destination {
    pub node_id: Option<uuid::Uuid>,
    folders: Vec<String>,
    entries: Vec<Entry>,
    name: String,
    text: String,
}

const MISSING: &str = "Linked note not found.";
const AMBIGUOUS: &str = "Multiple notes match this link. Specify a folder.";

pub(super) fn normalize(
    current: &[String],
    target: &str,
    wiki: bool,
) -> Result<(Vec<String>, String, bool)> {
    let mut parts = target.split('/');
    let leaf = parts.next_back().ok_or(MISSING)?;
    validate_component(leaf)?;
    let wanted = if markdown(leaf) {
        leaf.to_owned()
    } else {
        format!("{leaf}.md")
    };
    let global = wiki && !target.contains('/');
    let mut folders = if target.starts_with('/')
        || (wiki && !target.starts_with("./") && !target.starts_with("../"))
    {
        Vec::new()
    } else {
        current.to_vec()
    };
    for (index, part) in parts.enumerate() {
        match part {
            "" if index == 0 => (),
            "." => (),
            ".." => {
                folders.pop().ok_or("This link leaves the vault.")?;
            }
            name => {
                validate_component(name)?;
                folders.push(name.into());
            }
        }
    }

    Ok((folders, wanted, global))
}

impl Vault {
    pub fn follow(
        &self,
        session: u32,
        current: &[String],
        target: &str,
        wiki: bool,
    ) -> Result<Destination> {
        let (folders, wanted, global) = normalize(current, target, wiki)?;
        // Search subfolders only for bare wiki names.
        let mut pending = vec![folders];
        let mut found = None;
        let key = wanted.to_lowercase();
        while let Some(path) = pending.pop() {
            let entries = self.list(session, &path)?;
            let mut matched = None;
            for item in &entries {
                if item.folder {
                    if global {
                        let mut child = path.clone();
                        child.push(item.name.clone());
                        pending.push(child);
                    }
                } else if item.name.to_lowercase() == key {
                    if found.is_some() || matched.is_some() {
                        return Err(AMBIGUOUS);
                    }
                    matched = Some(item.name.clone());
                }
            }
            if let Some(name) = matched {
                found = Some((path, name, entries));
            }
        }
        let (folders, name, entries) = found.ok_or(MISSING)?;
        let (text, node_id) = match self.document(session, &folders, &name, None)? {
            super::identity::Document::Plain(text) => (text, None),
            super::identity::Document::Tracked { text, node_id } => (text, Some(node_id)),
        };
        Ok(Destination {
            node_id,
            folders,
            entries,
            name,
            text,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn resolve_after_restart_and_reject_ambiguous_or_unsafe_links() {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir(root.path().join("Notes")).unwrap();
        let path = ["Notes".into()];
        {
            let mut vault = Vault::default();
            let id = vault.open(root.path()).unwrap().session;
            vault
                .save(id, &[], "Start.md", None, "[[My note]]")
                .unwrap();
            vault.save(id, &path, "My note.MD", None, "saved").unwrap();
        }
        let mut vault = Vault::default();
        let id = vault.open(root.path()).unwrap().session;
        let result = vault.follow(id, &[], "My note", true).unwrap();
        assert_eq!(result.folders, path);
        assert_eq!(result.text, "saved");
        for target in ["../Start.md", "/Start", ".././Start.md"] {
            assert_eq!(
                vault.follow(id, &path, target, false).unwrap().text,
                "[[My note]]"
            );
        }
        vault.save(id, &[], "My note.md", None, "other").unwrap();
        assert_eq!(
            vault.follow(id, &[], "My note", true).err(),
            Some(AMBIGUOUS)
        );
        assert_eq!(
            vault.follow(id, &[], "Notes/My note", true).unwrap().text,
            "saved"
        );
        for target in [
            "missing",
            "../Start",
            "//Start",
            "C:/Start",
            r"..\Start",
            "https://host/Start",
        ] {
            assert!(vault.follow(id, &[], target, false).is_err());
        }
        vault.open(root.path()).unwrap();
        assert!(vault.follow(id, &[], "Start", true).is_err());
    }
}
