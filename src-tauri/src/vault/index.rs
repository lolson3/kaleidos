use super::{links::normalize, Result, Vault};
use percent_encoding::percent_decode_str;
use pulldown_cmark::{Event, LinkType, Options, Parser, Tag};
use serde::Serialize;
use std::collections::{BTreeSet, HashMap};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

#[derive(Default, Serialize, Debug, PartialEq)]
pub struct Index {
    pub relationships: Option<super::relationships::Snapshot>,
    pub relationship_error: bool,
    pub identities: std::collections::BTreeMap<String, uuid::Uuid>,
    pub disconnected: usize,
    pub identity_error: bool,
    pub nodes: Vec<String>,
    edges: BTreeSet<(String, String)>,
    skipped: usize,
    unresolved: usize,
}

pub struct Scan {
    vault: Vault,
    stopped: Arc<AtomicBool>,
}

impl Vault {
    pub fn start_scan(&mut self, session: u32, request: String) -> Result<Scan> {
        let root = Some(self.directory(session, &[])?);
        self.stop_scan();
        let stopped = Arc::new(AtomicBool::new(false));
        self.scan = Some((request, stopped.clone()));
        Ok(Scan {
            vault: Vault {
                session,
                root,
                ..Default::default()
            },
            stopped,
        })
    }

    pub fn cancel_scan(&mut self, request: &str) {
        if self.scan.as_ref().is_some_and(|(id, _)| id == request) {
            self.stop_scan();
        }
    }

    pub(super) fn stop_scan(&mut self) {
        if let Some((_, stopped)) = self.scan.take() {
            stopped.store(true, Ordering::Relaxed);
        }
    }
}

// None means the name is ambiguous. Keep unreadable files in the lookup
// so a duplicate cannot silently redirect a bare link to another note.
type Lookup = HashMap<String, Option<String>>;

fn register(map: &mut Lookup, key: &str, path: &str) {
    map.entry(key.to_lowercase())
        .and_modify(|value| *value = None)
        .or_insert_with(|| Some(path.into()));
}

impl Scan {
    fn check(&self) -> Result<()> {
        if self.stopped.load(Ordering::Relaxed) {
            Err("Indexing cancelled.")
        } else {
            Ok(())
        }
    }

    pub fn build(self) -> Result<Index> {
        let mut result = Index::default();
        let mut paths = Lookup::new();
        let mut names = Lookup::new();
        let mut pending = vec![vec![]];
        let id = self.vault.session;
        while let Some(folder) = pending.pop() {
            self.check()?;
            let items = match self.vault.list(id, &folder) {
                Ok(items) => items,
                Err(error) if folder.is_empty() => return Err(error),
                Err(_) => {
                    result.skipped += 1;
                    continue;
                }
            };
            for item in items {
                let mut parts = folder.clone();
                parts.push(item.name.clone());
                if item.folder {
                    pending.push(parts);
                } else {
                    let path = parts.join("/");
                    register(&mut paths, &path, &path);
                    register(&mut names, &item.name, &path);
                    result.nodes.push(path);
                }
            }
        }
        result.nodes.sort();
        let mut unreadable = BTreeSet::new();
        for source in &result.nodes {
            self.check()?;
            let mut folder: Vec<String> = source.split('/').map(String::from).collect();
            let name = folder.pop().unwrap();
            let Ok(text) = self.vault.read(id, &folder, &name) else {
                unreadable.insert(source.clone());
                result.skipped += 1;
                continue;
            };
            for event in Parser::new_ext(&text, Options::ENABLE_WIKILINKS) {
                let Event::Start(Tag::Link {
                    link_type,
                    dest_url,
                    ..
                }) = event
                else {
                    continue;
                };
                self.check()?;
                let wiki = matches!(link_type, LinkType::WikiLink { .. });
                let raw = dest_url.trim().split('#').next().unwrap();
                let target = if wiki {
                    raw.into()
                } else {
                    let Ok(decoded) = percent_decode_str(raw).decode_utf8() else {
                        continue;
                    };
                    decoded
                };
                if target.is_empty()
                    || target.contains([':', '\\', '?'])
                    || target.starts_with("//")
                {
                    continue;
                }
                let resolved = normalize(&folder, &target, wiki)
                    .ok()
                    .and_then(|(mut parts, leaf, global)| {
                        if global {
                            names.get(&leaf.to_lowercase())
                        } else {
                            parts.push(leaf);
                            paths.get(&parts.join("/").to_lowercase())
                        }
                    })
                    .and_then(Option::as_ref);
                match resolved {
                    Some(path) => {
                        result.edges.insert((source.clone(), path.clone()));
                    }
                    None => result.unresolved += 1,
                }
            }
        }
        result.nodes.retain(|path| !unreadable.contains(path));
        result.edges.retain(|(_, path)| !unreadable.contains(path));
        match self.vault.identities(id) {
            Ok(Some(map)) => {
                match self.vault.relationships(id, map.vault) {
                    Ok(snapshot) => result.relationships = Some(snapshot),
                    Err(_) => result.relationship_error = true,
                }
                for b in map.nodes {
                    self.check()?;
                    if result.nodes.binary_search(&b.path).is_ok() && b.verified(&self.vault, id) {
                        result.identities.insert(b.path, b.id);
                    } else {
                        result.disconnected += 1;
                    }
                }
            }
            Ok(None) => {}
            Err(_) => result.identity_error = true,
        }
        self.check()?;
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    #[ignore = "set KALEIDOS_FIXTURE to an installed disposable vault"]
    fn installed_fixture_round_trip() {
        let root = std::path::PathBuf::from(std::env::var_os("KALEIDOS_FIXTURE").unwrap());
        let mut vault = Vault::default();
        let mut previous = None;
        for _ in 0..2 {
            let session = vault.open(&root).unwrap().session;
            let index = vault
                .start_scan(session, "fixture".into())
                .unwrap()
                .build()
                .unwrap();
            assert!(!index.nodes.is_empty());
            assert_eq!(
                (index.unresolved, index.skipped, index.disconnected),
                (0, 0, 0)
            );
            assert!(!index.identity_error && !index.relationship_error);
            assert_eq!(index.nodes.len(), index.identities.len());
            let snapshot = serde_json::to_value(index.relationships.as_ref().unwrap()).unwrap();
            let edges = snapshot["edges"].as_array().unwrap();
            let ids: BTreeSet<_> = index.identities.values().map(ToString::to_string).collect();
            for edge in edges {
                for side in ["from", "to"] {
                    assert!(ids.contains(edge[side].as_str().unwrap()));
                }
            }
            for (path, id) in &index.identities {
                let card = serde_json::to_value(vault.node_card(session, path, Some(*id)).unwrap())
                    .unwrap();
                assert_eq!(card["path"], path.as_str());
                assert!(!card["excerpt"].as_str().unwrap().is_empty(), "{path}");
                assert!(
                    !card["frontmatter"].as_str().unwrap().ends_with('…'),
                    "{path}"
                );
                assert_eq!(
                    vault
                        .follow(session, &[], &format!("/{path}"), false)
                        .unwrap()
                        .node_id,
                    Some(*id)
                );
            }
            let selected = index
                .identities
                .values()
                .take(2)
                .map(|id| crate::vault::context::Selection::Node { node_id: *id })
                .collect::<Vec<_>>();
            let context = vault
                .preview_selection(session, &selected, &[], 16384)
                .unwrap();
            assert!(
                serde_json::to_value(context).unwrap()["bytes"]
                    .as_u64()
                    .unwrap()
                    > 2
            );
            let rows = vault.timeline(session, None).unwrap().records;
            assert!(!rows.is_empty());
            for row in rows {
                // Exercise chronological insertion and reversal only in an isolated copy.
                let temp = tempfile::tempdir().unwrap();
                let history = temp.path().join(".kaleidos/history");
                fs::create_dir_all(history.join("objects")).unwrap();
                let source = root.join(".kaleidos/history");
                let file = format!("{}.json", row.id);
                let mut record: serde_json::Value =
                    serde_json::from_slice(&fs::read(source.join(&file)).unwrap()).unwrap();
                record["path"] = "Review.md".into();
                record["node_id"] = serde_json::Value::Null;
                fs::write(history.join(&file), serde_json::to_vec(&record).unwrap()).unwrap();
                let object = source.join("objects").join(&row.after);
                fs::copy(&object, history.join("objects").join(&row.after)).unwrap();
                let original = fs::read_to_string(object).unwrap();
                fs::write(temp.path().join("Review.md"), &original).unwrap();
                let mut copy = Vault::default();
                let id = copy.open(temp.path()).unwrap().session;
                assert!(copy
                    .save(id, &[], "Review.md", Some(&original), "Changed")
                    .unwrap());
                let changes = copy.timeline(id, None).unwrap().records;
                assert_eq!(changes[1].id, row.id);
                assert!(copy
                    .restore(
                        id,
                        crate::vault::history::Restore {
                            id: row.id.clone(),
                            path: "Review.md".into(),
                            snapshot: row.after.clone(),
                            expected: Some(changes[0].after.clone()),
                            pending: false
                        }
                    )
                    .unwrap());
                assert_eq!(copy.read(id, &[], "Review.md").unwrap(), original);
                let detail = vault.revision(session, &row.id, false).unwrap();
                assert!(detail.target.is_some());
                let detail = serde_json::to_value(detail).unwrap();
                assert!(
                    detail["before"].is_string()
                        && detail["after"].is_string()
                        && detail["diff"].is_string()
                );
            }
            println!(
                "{} tracked cards, {} links, {} authored relationships",
                ids.len(),
                index.edges.len(),
                edges.len()
            );
            if let Some(first) = previous {
                assert_eq!(index, first);
            }
            previous = Some(index);
            vault.close();
        }
    }

    #[test]
    #[ignore = "requires the local fixtures/Notes vault"]
    fn notes_fixture_matches_the_walkthrough() {
        let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../fixtures/Notes");
        let mut vault = Vault::default();
        let id = vault.open(&fixture).unwrap().session;
        let baseline = vault
            .start_scan(id, "fixture".into())
            .unwrap()
            .build()
            .unwrap();
        assert_eq!(
            (
                baseline.nodes.len(),
                baseline.edges.len(),
                baseline.unresolved,
                baseline.skipped
            ),
            (19, 56, 2, 0)
        );
        let sources: BTreeSet<_> = baseline
            .edges
            .iter()
            .filter(|(_, to)| to == "First Light.md")
            .map(|(from, _)| from.as_str())
            .collect();
        assert_eq!(
            sources,
            BTreeSet::from([
                "Readme.MD",
                "Producer Notes.md",
                "Listening Walk.md",
                "Studio/Log.md",
                "Studio/Rough Cut.md",
                "Testcc3f33-copy.md"
            ])
        );
        assert_eq!(
            baseline
                .edges
                .iter()
                .filter(|(from, _)| from == "First Light.md")
                .count(),
            5
        );
        assert!(!baseline
            .edges
            .iter()
            .any(|(a, b)| a == "Quiet Room.md" || b == "Quiet Room.md"));
        assert!(vault.follow(id, &[], "Log", true).is_err());
        assert!(vault.follow(id, &[], "Lost Reel", true).is_err());
        for path in &baseline.nodes {
            vault.follow(id, &[], &format!("/{path}"), false).unwrap();
        }

        // Exercise the guide's edit only in a disposable copy.
        let temp = tempfile::tempdir().unwrap();
        for path in &baseline.nodes {
            let dest = temp.path().join(path);
            fs::create_dir_all(dest.parent().unwrap()).unwrap();
            fs::copy(fixture.join(path), dest).unwrap();
        }
        let id = vault.open(temp.path()).unwrap().session;
        let original = vault.read(id, &[], "Quiet Room.md").unwrap();
        let draft = format!("{original}\n\n[[First Light]]");
        vault
            .save(id, &[], "Quiet Room.md", Some(&original), &draft)
            .unwrap();
        let updated = vault
            .start_scan(id, "edit".into())
            .unwrap()
            .build()
            .unwrap();
        assert_eq!(updated.edges.len(), 57);
        assert!(updated
            .edges
            .contains(&("Quiet Room.md".into(), "First Light.md".into())));
        vault
            .save(id, &[], "Quiet Room.md", Some(&draft), &original)
            .unwrap();
        assert_eq!(
            vault
                .start_scan(id, "restore".into())
                .unwrap()
                .build()
                .unwrap(),
            baseline
        );
    }

    #[test]
    fn rebuild_from_disk() {
        let root = tempfile::tempdir().unwrap();
        let write = |name: &str, text: &str| fs::write(root.path().join(name), text).unwrap();
        fs::create_dir(root.path().join("Notes")).unwrap();
        write(
            "Home.md",
            "[[My note|Alias]] [again](Notes/My%20note.md#part) [[Missing]]\n\n",
        );
        write(
            "Notes/My note.md",
            "[back](../Home.md) [web](https://example.com) [[Twin]]",
        );
        write("Twin.md", "");
        write("Notes/Twin.md", "");
        write(
            "Alone.md",
            "`[[Home]]` ![[Home]] ![image](Home.md)\n\n~~~\n[[Home]]\n~~~",
        );
        fs::write(root.path().join("bad.md"), [255]).unwrap();
        let mut vault = Vault::default();
        let id = vault.open(root.path()).unwrap().session;
        let mut build = || {
            vault
                .start_scan(id, "test".into())
                .unwrap()
                .build()
                .unwrap()
        };
        let index = build();
        assert_eq!(index, build());
        assert_eq!(index.skipped, 1);
        assert_eq!(index.unresolved, 2);
        assert_eq!(index.nodes.len(), 5);
        assert_eq!(
            index.edges,
            BTreeSet::from([
                ("Home.md".into(), "Notes/My note.md".into()),
                ("Notes/My note.md".into(), "Home.md".into())
            ])
        );
        write("Home.md", "[[Notes/Twin]]");
        fs::remove_file(root.path().join("Notes/My note.md")).unwrap();
        let next = build();
        assert_eq!(next.nodes.len(), 4);
        assert_eq!(
            next.edges,
            BTreeSet::from([("Home.md".into(), "Notes/Twin.md".into())])
        );
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 5);
    }

    #[test]
    fn saved_links_survive_reopen_and_rebuild() {
        let root = tempfile::tempdir().unwrap();
        let mut vault = Vault::default();
        let id = vault.open(root.path()).unwrap().session;
        vault.save(id, &[], "Start.md", None, "Before").unwrap();
        vault.save(id, &[], "Topic.md", None, "Topic").unwrap();
        let initial = vault
            .start_scan(id, "first".into())
            .unwrap()
            .build()
            .unwrap();
        assert!(initial.edges.is_empty());
        vault
            .save(
                id,
                &[],
                "Start.md",
                Some("Before"),
                "[[Topic#Heading|Read]]",
            )
            .unwrap();
        drop(vault);
        let mut reopened = Vault::default();
        let id = reopened.open(root.path()).unwrap().session;
        let index = reopened
            .start_scan(id, "second".into())
            .unwrap()
            .build()
            .unwrap();
        assert_eq!(
            index.edges,
            BTreeSet::from([("Start.md".into(), "Topic.md".into())])
        );
    }

    #[test]
    fn cancel_or_switch_stops_old_scans() {
        let root = tempfile::tempdir().unwrap();
        let mut vault = Vault::default();
        let id = vault.open(root.path()).unwrap().session;
        let scan = vault.start_scan(id, "first".into()).unwrap();
        vault.cancel_scan("first");
        assert!(scan.build().is_err());
        let scan = vault.start_scan(id, "second".into()).unwrap();
        vault.open(root.path()).unwrap();
        assert!(scan.build().is_err());
        assert!(vault.start_scan(id, "old".into()).is_err());
    }
}
