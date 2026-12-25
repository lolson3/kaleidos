use super::*;
use crate::vault::history::Restore;
use std::fs;
use tempfile::tempdir;

fn assign(v: &Vault, s: u32, path: &str, text: &str, id: Option<Uuid>) -> Status {
    let st = v.node_identity(s, path, text, None).unwrap();
    v.node_identity(
        s,
        path,
        text,
        Some(Assignment {
            revision: st.revision,
            evidence: st.evidence,
            reconnect: id,
        }),
    )
    .unwrap()
}

#[test]
fn navigation_and_context_follow_verified_nodes_only() {
    use crate::vault::{context::Selection, Change};
    let root = tempdir().unwrap();
    let mut v = Vault::default();
    let s = v.open(root.path()).unwrap().session;
    let a = root.path().join("Old.md");
    fs::write(&a, "intended").unwrap();
    let id = assign(&v, s, "Old.md", "intended", None).current.unwrap();
    assert!(
        matches!(v.document(s,&[],"Old.md",None).unwrap(), Document::Tracked{node_id,..} if node_id==id)
    );
    let selected = [Selection::Node { node_id: id }];
    fs::create_dir(root.path().join("New")).unwrap();
    fs::write(root.path().join("New/CONTEXT.md"), "new guidance").unwrap();
    fs::rename(&a, root.path().join("New/Log.md")).unwrap();
    fs::write(&a, "replacement").unwrap();
    assert!(v.document(s, &[], "Old.md", Some(id)).is_err());
    assert!(v.preview_selection(s, &selected, &[], 4096).is_err());
    assign(&v, s, "New/Log.md", "intended", Some(id));
    assign(&v, s, "Old.md", "replacement", None);
    assert!(v.check_node(s, &[], "Old.md", id).is_err());
    assert!(v
        .save_change(
            s,
            &[],
            "Old.md",
            Some("replacement"),
            "draft",
            Change {
                expected_node: Some(id),
                restored_from: None
            }
        )
        .is_err());
    assert_eq!(fs::read_to_string(&a).unwrap(), "replacement");
    let path = v.resolve_node(s, id).unwrap();
    assert_eq!(
        v.follow(s, &[], &format!("/{path}"), false)
            .unwrap()
            .node_id,
        Some(id)
    );
    let preview =
        serde_json::to_string(&v.preview_selection(s, &selected, &[], 4096).unwrap()).unwrap();
    assert!(
        preview.contains("New/Log.md")
            && preview.contains("new guidance")
            && preview.contains("intended")
    );
    assert!(!preview.contains("replacement"));
    let excluded = serde_json::to_string(
        &v.preview_selection(s, &selected, &["New/CONTEXT.md".into()], 4096)
            .unwrap(),
    )
    .unwrap();
    assert!(!excluded.contains("new guidance"));
    assert!(v
        .preview_selection(
            s,
            &[Selection::Node {
                node_id: Uuid::new_v4()
            }],
            &[],
            4096
        )
        .is_err());
}

#[test]
fn portable_bytes_reopen_copy_move_and_restore() {
    let root = tempdir().unwrap();
    let a = root.path().join("A.md");
    let base = "\u{feff}---\r\ncustom: [a,b]\r\n---\r\n# Title\r\n";
    fs::write(&a, base).unwrap();
    let mut v = Vault::default();
    let s = v.open(root.path()).unwrap().session;
    assert!(v
        .node_identity(s, "A.md", base, None)
        .unwrap()
        .current
        .is_none());
    assert!(v
        .start_scan(s, "first".into())
        .unwrap()
        .build()
        .unwrap()
        .identities
        .is_empty());
    assert!(!root.path().join(".kaleidos").exists());
    let st = assign(&v, s, "A.md", base, None);
    let id = st.current.unwrap();
    assert_eq!(fs::read(&a).unwrap(), base.as_bytes());
    fs::copy(&a, root.path().join("B.md")).unwrap();
    assert_ne!(assign(&v, s, "B.md", base, None).current, Some(id));
    assert!(v.save(s, &[], "A.md", Some(base), "new").unwrap());
    let row = v.timeline(s, Some("A.md")).unwrap().records.remove(0);
    let moved = root.path().join("Field/Log.md");
    fs::create_dir(moved.parent().unwrap()).unwrap();
    fs::rename(&a, &moved).unwrap();
    fs::write(&a, "new").unwrap();
    let s = v.open(root.path()).unwrap().session;
    assert!(v.save(s, &[], "A.md", Some("new"), "bad").is_err());
    assert!(v
        .save(s, &["Field".into()], "Log.md", Some("new"), "bad")
        .is_err());
    assert_eq!(v.revision(s, &row.id, false).unwrap().target, None);
    let mut req = Restore {
        id: row.id.clone(),
        path: "A.md".into(),
        snapshot: row.before.unwrap(),
        expected: Some(row.after),
        pending: false,
    };
    assert!(v
        .restore(
            s,
            Restore {
                id: req.id.clone(),
                path: req.path.clone(),
                snapshot: req.snapshot.clone(),
                expected: req.expected.clone(),
                pending: false
            }
        )
        .is_err());
    let path = "Field/Log.md";
    let status = assign(&v, s, path, "new", Some(id));
    assert_eq!(status.vault, st.vault);
    assert_eq!(v.timeline(s, Some(path)).unwrap().records[0].id, row.id);
    assert!(v.timeline(s, Some("A.md")).unwrap().records.is_empty());
    assert!(v.save(s, &[], "A.md", Some("new"), "bad").is_err());
    assert_ne!(assign(&v, s, "A.md", "new", None).current, Some(id));
    assert_eq!(
        v.revision(s, &row.id, false).unwrap().target.as_deref(),
        Some(path)
    );
    req.path = path.into();
    assert!(v.restore(s, req).unwrap());
    assert_eq!(fs::read_to_string(&moved).unwrap(), base);
    assert_eq!(fs::read_to_string(&a).unwrap(), "new");
    fs::write(&moved, "external").unwrap();
    let mut reopened = Vault::default();
    let s = reopened.open(root.path()).unwrap().session;
    let index = reopened
        .start_scan(s, "graph".into())
        .unwrap()
        .build()
        .unwrap();
    assert_eq!(index.identities[path], id);
    assert_eq!(index.disconnected, 0);
    assert_eq!(reopened.timeline(s, Some(path)).unwrap().records.len(), 2);
}

#[test]
fn stale_approval_malformed_map_and_legacy_records() {
    let root = tempdir().unwrap();
    let mut v = Vault::default();
    let s = v.open(root.path()).unwrap().session;
    v.save(s, &[], "A.md", None, "a").unwrap();
    v.save(s, &[], "B.md", None, "b").unwrap();
    let st = v.node_identity(s, "A.md", "a", None).unwrap();
    assign(&v, s, "B.md", "b", None);
    assert!(v
        .node_identity(
            s,
            "A.md",
            "a",
            Some(Assignment {
                revision: st.revision,
                evidence: st.evidence,
                reconnect: None
            })
        )
        .is_err());
    assert!(v.node_identity(s, "A.md", "stale", None).is_err());
    assign(&v, s, "A.md", "a", None);
    let rows = v.timeline(s, None).unwrap().records;
    assert_eq!(rows.len(), 2);
    assert!(v.revision(s, &rows[0].id, false).unwrap().target.is_none());
    let file = root.path().join(".kaleidos/identity.json");
    let mut map = v.identities(s).unwrap().unwrap();
    map.nodes.push(map.nodes[0].clone());
    fs::write(&file, serde_json::to_vec(&map).unwrap()).unwrap();
    assert!(v.identities(s).is_err());
    fs::write(&file, "broken").unwrap();
    assert!(v.save(s, &[], "A.md", Some("a"), "bad").is_err());
    assert_eq!(v.read(s, &[], "A.md").unwrap(), "a");
    assert!(
        v.start_scan(s, "test".into())
            .unwrap()
            .build()
            .unwrap()
            .identity_error
    );
    assert_eq!(fs::read_to_string(file).unwrap(), "broken");
}

#[test]
fn same_bytes_replaced_during_save_are_not_overwritten() {
    let root = tempdir().unwrap();
    let a = root.path().join("A.md");
    fs::write(&a, "base").unwrap();
    let mut v = Vault::default();
    let s = v.open(root.path()).unwrap().session;
    let id = assign(&v, s, "A.md", "base", None).current;
    v.after_stage = Some(Box::new(move || {
        fs::rename(&a, a.with_extension("old")).unwrap();
        fs::write(&a, "base").unwrap();
    }));
    assert!(v.save(s, &[], "A.md", Some("base"), "bad").is_err());
    assert_eq!(assign(&v, s, "A.md", "base", id).current, id);
}

#[test]
fn a_second_window_cannot_publish_a_stale_map() {
    let root = tempdir().unwrap();
    let mut v = Vault::default();
    let s = v.open(root.path()).unwrap().session;
    fs::write(root.path().join("A.md"), "a").unwrap();
    assign(&v, s, "A.md", "a", None);
    let meta = storage::child(&v.directory(s, &[]).unwrap(), ".kaleidos", false)
        .unwrap()
        .unwrap();
    let guard = lock(&meta).unwrap();
    assert!(v.save(s, &[], "A.md", Some("a"), "other").is_err());
    drop(guard);
    assert!(v.save(s, &[], "A.md", Some("a"), "other").unwrap());
}
