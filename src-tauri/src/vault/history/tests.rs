use super::*;
use std::fs;
use tempfile::tempdir;

fn request(row: &Record, snapshot: &str, expected: Option<&str>) -> Restore {
    Restore {
        id: row.id.clone(),
        path: row.path.clone(),
        snapshot: snapshot.into(),
        expected: expected.map(content_id),
        pending: row.pending,
    }
}

#[test]
fn timeline_survives_reopen_and_restore_adds_a_revision() {
    let root = tempdir().unwrap();
    let path = root.path().join("Notes/A.md");
    fs::create_dir(path.parent().unwrap()).unwrap();
    let base = "\u{feff}# Café\r\nBefore\r\n";
    fs::write(&path, base).unwrap();
    let mut vault = Vault::default();
    let id = vault.open(root.path()).unwrap().session;
    assert!(vault.timeline(id, None).unwrap().records.is_empty());
    assert!(!root.path().join(".kaleidos").exists());
    let folders = ["Notes".into()];
    assert!(vault
        .save(id, &folders, "A.md", Some(base), "After\n")
        .unwrap());
    vault.save(id, &[], "A.md", None, "Unrelated").unwrap();
    assert!(vault.list(id, &[".KALEIDOS".into()]).is_err());
    assert_eq!(vault.list(id, &[]).unwrap().len(), 2);
    assert_eq!(
        vault
            .start_scan(id, "test".into())
            .unwrap()
            .build()
            .unwrap()
            .nodes
            .len(),
        2
    );
    drop(vault);
    let mut vault = Vault::default();
    let id = vault.open(root.path()).unwrap().session;
    assert_eq!(vault.timeline(id, None).unwrap().records.len(), 2);
    let timeline = vault.timeline(id, Some("Notes/A.md")).unwrap();
    assert_eq!(timeline.records.len(), 1);
    let row = &timeline.records[0];
    let detail = vault.revision(id, &row.id, false).unwrap();
    assert_eq!(detail.before.as_deref(), Some(base));
    assert!(detail.diff.unwrap().contains("+After"));
    assert!(vault
        .restore(
            id,
            request(row, row.before.as_ref().unwrap(), Some("After\n"))
        )
        .unwrap());
    assert_eq!(fs::read_to_string(path).unwrap(), base);
    let restored = vault.timeline(id, Some("Notes/A.md")).unwrap();
    assert_eq!(restored.records.len(), 2);
    let latest = &restored.records[0];
    assert_eq!(latest.restored_from.as_ref(), Some(&row.id));
    assert_eq!(latest.before.as_ref(), Some(&row.after));
    assert_eq!(latest.after, content_id(base));
    assert!(!latest.gap);
    assert_eq!(
        fs::read_dir(root.path().join(".kaleidos/history/objects"))
            .unwrap()
            .count(),
        3
    );
}

#[test]
fn external_writes_deletions_and_session_changes() {
    let root = tempdir().unwrap();
    let path = root.path().join("A.md");
    let mut vault = Vault::default();
    let id = vault.open(root.path()).unwrap().session;
    vault.save(id, &[], "A.md", None, "first").unwrap();
    fs::write(&path, "external").unwrap();
    assert!(vault.save(id, &[], "A.md", Some("first"), "wrong").is_err());
    vault
        .save(id, &[], "A.md", Some("external"), "second")
        .unwrap();
    let timeline = vault.timeline(id, None).unwrap();
    assert_eq!(timeline.records.len(), 2);
    assert!(timeline.records[0].gap);
    let row = &timeline.records[1];
    fs::write(&path, "changed").unwrap();
    assert_eq!(
        vault.restore(id, request(row, &row.after, Some("second"))),
        Err(STALE)
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), "changed");
    fs::remove_file(&path).unwrap();
    assert_eq!(
        vault.restore(id, request(row, &row.after, Some("changed"))),
        Err(STALE)
    );
    vault.restore(id, request(row, &row.after, None)).unwrap();
    assert_eq!(fs::read_to_string(path).unwrap(), "first");
    assert_eq!(
        vault.restore(id, request(row, &row.after, None)),
        Err(STALE)
    );
    let mut forged = request(row, &row.after, None);
    forged.path = "../escape.md".into();
    assert!(vault.restore(id, forged).is_err());
    assert!(vault.revision(id, "../bad", false).is_err());
    vault.open(root.path()).unwrap();
    assert!(vault.timeline(id, None).is_err());
    assert!(vault.restore(id, request(row, &row.after, None)).is_err());
}

#[test]
fn interrupted_records_are_reviewable_but_never_replayed() {
    let root = tempdir().unwrap();
    let mut vault = Vault::default();
    let id = vault.open(root.path()).unwrap().session;
    let path = root.path().join("A.md");
    fs::write(&path, "base").unwrap();
    let pending = vault
        .prepare(id, "A.md".into(), Some("base"), "draft", None, None)
        .unwrap();
    let key = pending.id.clone();
    drop(pending);
    for actual in ["base", "draft", "other"] {
        fs::write(&path, actual).unwrap();
        let session = vault.open(root.path()).unwrap().session;
        let timeline = vault.timeline(session, None).unwrap();
        assert!(timeline.records[0].pending);
        assert_eq!(
            vault
                .revision(session, &key, true)
                .unwrap()
                .after
                .as_deref(),
            Some("draft")
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), actual);
    }
}

#[test]
fn history_storage_failure_prevents_note_replacement() {
    let root = tempdir().unwrap();
    let outside = tempdir().unwrap();
    let meta = root.path().join(".kaleidos");
    #[cfg(windows)]
    junction::create(outside.path(), &meta).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(outside.path(), &meta).unwrap();
    let mut vault = Vault::default();
    let path = root.path().join("A.md");
    fs::write(&path, "base").unwrap();
    let id = vault.open(root.path()).unwrap().session;
    assert!(vault.save(id, &[], "A.md", Some("base"), "draft").is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), "base");
    assert_eq!(fs::read_dir(outside.path()).unwrap().count(), 0);
    assert_eq!(fs::read_dir(root.path()).unwrap().count(), 2);
}

#[test]
fn intact_side_of_a_change_remains_recoverable() {
    let root = tempdir().unwrap();
    let mut vault = Vault::default();
    let id = vault.open(root.path()).unwrap().session;
    fs::write(root.path().join("A.md"), "before").unwrap();
    vault
        .save(id, &[], "A.md", Some("before"), "after")
        .unwrap();
    let timeline = vault.timeline(id, None).unwrap();
    let row = &timeline.records[0];
    fs::remove_file(
        root.path()
            .join(".kaleidos/history/objects")
            .join(&row.after),
    )
    .unwrap();
    let detail = vault.revision(id, &row.id, false).unwrap();
    assert_eq!(detail.before.as_deref(), Some("before"));
    assert!(detail.diff.is_none() && detail.after.is_none());
    vault
        .restore(
            id,
            request(row, row.before.as_ref().unwrap(), Some("after")),
        )
        .unwrap();
    assert_eq!(vault.read(id, &[], "A.md").unwrap(), "before");
}

#[test]
fn unavailable_objects_never_turn_into_empty_restores() {
    let root = tempdir().unwrap();
    let mut vault = Vault::default();
    let id = vault.open(root.path()).unwrap().session;
    vault.save(id, &[], "A.md", None, "base").unwrap();
    let timeline = vault.timeline(id, None).unwrap();
    let row = &timeline.records[0];
    let folder = root.path().join(".kaleidos/history");
    let object = folder.join("objects").join(&row.after);
    fs::write(root.path().join("A.md"), "changed").unwrap();
    fs::write(folder.join("partial.pending"), "{").unwrap();
    fs::write(&object, "").unwrap();
    assert!(vault.revision(id, &row.id, false).is_err());
    fs::remove_file(&object).unwrap();
    let summary = vault.timeline(id, None).unwrap();
    assert_eq!(summary.records.len(), 1);
    assert_eq!(summary.damaged, 1);
    assert!(vault
        .restore(id, request(row, &row.after, Some("changed")))
        .is_err());
    assert_eq!(
        fs::read_to_string(root.path().join("A.md")).unwrap(),
        "changed"
    );

    struct Archive;
    impl SnapshotStore for Archive {
        fn put(&self, _: &str, _: &[u8]) -> Result<()> {
            Err("Read only")
        }
        fn get(&self, _: &str) -> Result<Vec<u8>> {
            Ok(b"base".to_vec())
        }
    }
    assert_eq!(load(&Archive, &row.after).unwrap(), "base");
    assert!(load(&Archive, &content_id("wrong")).is_err());
}
