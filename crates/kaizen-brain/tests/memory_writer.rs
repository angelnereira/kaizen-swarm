use kaizen_brain::{MemoryCommand, MemoryOp, MemoryWriter};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_root(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!(
        "kaizen-brain-int-{label}-{}-{nanos}",
        std::process::id()
    ));
    if dir.exists() {
        let _ = fs::remove_dir_all(&dir);
    }
    fs::create_dir_all(&dir).expect("create temp root");
    dir
}

fn cleanup(dir: &Path) {
    let _ = fs::remove_dir_all(dir);
}

fn cmd(
    op: MemoryOp,
    note: &str,
    content: Option<&str>,
    expected_hash: Option<String>,
) -> MemoryCommand {
    MemoryCommand {
        op,
        note: note.to_string(),
        content: content.map(|s| s.to_string()),
        expected_hash,
        actor: "integration-test".to_string(),
        reason: "memory_writer integration test".to_string(),
    }
}

#[test]
fn flow_create_read_update_list() {
    let root = temp_root("flow");
    let writer = MemoryWriter::new(&root).expect("init writer");

    // create
    let create_receipt = writer.apply(cmd(
        MemoryOp::Create,
        "note-a.md",
        Some("# A\n\ninitial\n"),
        None,
    ));
    assert!(
        create_receipt.ok,
        "create failed: {:?}",
        create_receipt.error
    );
    let created_hash = create_receipt
        .hash
        .clone()
        .expect("create receipt should include hash");

    // read
    let note_path = root.join("note-a.md");
    let read_back = fs::read_to_string(&note_path).expect("read created note");
    assert_eq!(read_back, "# A\n\ninitial\n");

    // update
    let update_receipt = writer.apply(cmd(
        MemoryOp::Update,
        "note-a.md",
        Some("# A\n\nupdated\n"),
        Some(created_hash),
    ));
    assert!(
        update_receipt.ok,
        "update failed: {:?}",
        update_receipt.error
    );
    let updated_hash = update_receipt
        .hash
        .clone()
        .expect("update receipt should include hash");
    assert_ne!(updated_hash, create_receipt.hash.unwrap());

    let read_updated = fs::read_to_string(&note_path).expect("read updated note");
    assert_eq!(read_updated, "# A\n\nupdated\n");

    // create a second note so list is meaningful
    let create_b = writer.apply(cmd(MemoryOp::Create, "note-b.md", Some("# B\n"), None));
    assert!(create_b.ok, "create b failed: {:?}", create_b.error);

    // list (flat root)
    let mut names: Vec<String> = fs::read_dir(&root)
        .expect("read root")
        .filter_map(|entry| {
            let entry = entry.ok()?;
            let path = entry.path();
            if path.is_file() {
                Some(entry.file_name().to_string_lossy().to_string())
            } else {
                None
            }
        })
        .collect();
    names.sort();
    assert_eq!(
        names,
        vec!["note-a.md".to_string(), "note-b.md".to_string()]
    );

    cleanup(&root);
}

#[test]
fn rejects_write_outside_root_via_path_traversal() {
    let root = temp_root("escape");
    let writer = MemoryWriter::new(&root).expect("init writer");

    let outside = root
        .parent()
        .expect("temp root should have parent")
        .join("escape.md");
    let _ = fs::remove_file(&outside);

    let receipt = writer.apply(cmd(MemoryOp::Create, "../escape.md", Some("escaped"), None));

    assert!(!receipt.ok, "path traversal must be rejected");
    assert_eq!(
        receipt.error.as_deref(),
        Some("note must be a plain filename in brain root")
    );
    assert!(
        !outside.exists(),
        "file must not be created outside brain root"
    );

    // also ensure nothing was written inside root
    let entries: Vec<String> = fs::read_dir(&root)
        .expect("read root")
        .filter_map(|e| e.ok().map(|e| e.file_name().to_string_lossy().to_string()))
        .collect();
    assert!(
        entries.is_empty(),
        "root should remain empty, got: {entries:?}"
    );

    cleanup(&root);
}

#[test]
fn does_not_create_note_subdirectories() {
    let root = temp_root("nosubdirs");
    let writer = MemoryWriter::new(&root).expect("init writer");

    // A nested path must be rejected by validation.
    let nested = writer.apply(cmd(MemoryOp::Create, "subdir/note.md", Some("nope"), None));
    assert!(!nested.ok, "nested note path must be rejected");
    assert_eq!(
        nested.error.as_deref(),
        Some("note must be a plain filename in brain root")
    );

    // A valid create should produce only a flat file in root.
    let ok = writer.apply(cmd(MemoryOp::Create, "flat.md", Some("ok"), None));
    assert!(ok.ok, "flat create failed: {:?}", ok.error);

    // Confirm: no subdirectories exist under root, only files.
    let mut dirs: Vec<String> = Vec::new();
    let mut files: Vec<String> = Vec::new();
    for entry in fs::read_dir(&root).expect("read root") {
        let entry = entry.expect("dir entry");
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if path.is_dir() {
            dirs.push(name);
        } else if path.is_file() {
            files.push(name);
        }
    }
    dirs.sort();
    files.sort();

    assert!(
        dirs.is_empty(),
        "no subdirectories should be created under brain root, found: {dirs:?}"
    );
    assert_eq!(files, vec!["flat.md".to_string()]);

    // Also confirm the rejected nested name did not create a directory.
    assert!(!root.join("subdir").exists(), "subdir must not exist");

    cleanup(&root);
}
