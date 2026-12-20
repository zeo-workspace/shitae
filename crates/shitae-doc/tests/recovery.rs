//! Unsaved edits written to a state directory and read back after the editor is gone.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use shitae_doc::recovery::{
    RecoveryError, RecoveryRecord, find_moved, read_recovery, recovery_path, remove_recovery,
    write_recovery,
};

type Outcome = Result<(), Box<dyn std::error::Error>>;

/// A directory of this test's own, removed at the end.
struct StateDir(PathBuf);

impl StateDir {
    fn new(name: &str) -> std::io::Result<Self> {
        let path = std::env::temp_dir().join(format!("shitae-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&path)?;
        Ok(StateDir(path))
    }
}

impl Drop for StateDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn record(path: &Path) -> RecoveryRecord {
    let now = SystemTime::now();
    RecoveryRecord {
        path: path.to_owned(),
        written: now,
        stamps: (Some(now - Duration::from_nanos(1_234_567_891)), None),
        conflict: true,
        document: "Document(\n  name: \"quoted \\\" 下絵\",\n)".to_owned(),
        fixtures: Some("// a comment\n".to_owned()),
    }
}

#[test]
fn edits_come_back_exactly_and_the_directory_is_created() -> Outcome {
    let state = StateDir::new("round-trip")?;
    let document = Path::new("/project/card.shitae");
    let file = recovery_path(&state.0, document);
    assert!(read_recovery(&file, document)?.is_none());
    let written = record(document);
    write_recovery(&file, &written)?;
    assert_eq!(read_recovery(&file, document)?, Some(written));
    remove_recovery(&file)?;
    remove_recovery(&file)?;
    assert!(read_recovery(&file, document)?.is_none());
    Ok(())
}

#[test]
fn documents_with_the_same_name_do_not_share_a_file() {
    let state = Path::new("/state");
    let one = recovery_path(state, Path::new("/a/card.shitae"));
    assert_ne!(one, recovery_path(state, Path::new("/b/card.shitae")));
    // Fixed: a changed hash would orphan the files an older Shitae left.
    assert_eq!(
        one,
        Path::new("/state/shitae/recovery/card-ff188e8153433d3a.ron")
    );
}

#[test]
fn edits_of_another_document_are_refused() -> Outcome {
    let state = StateDir::new("other")?;
    let file = state.0.join("collision.ron");
    write_recovery(&file, &record(Path::new("/a/card.shitae")))?;
    let read = read_recovery(&file, Path::new("/b/card.shitae"));
    assert!(matches!(read, Err(RecoveryError::OtherDocument(..))));
    Ok(())
}

#[test]
fn a_damaged_file_is_an_error_not_an_empty_result() -> Outcome {
    let state = StateDir::new("damaged")?;
    let file = state.0.join("card.ron");
    std::fs::write(&file, "(path: \"/a/ca")?;
    let read = read_recovery(&file, Path::new("/a/card.shitae"));
    assert!(matches!(read, Err(RecoveryError::Ron(..))));
    Ok(())
}

/// A move keeps a file's times; a document that is still where it was did not move.
#[test]
fn edits_follow_a_document_that_moved_and_no_other() -> Outcome {
    let state = StateDir::new("moved")?;
    let old = state.0.join("old/card.shitae");
    let here = state.0.join("new/card.shitae");
    let kept = record(&old);
    let file = recovery_path(&state.0, &old);
    assert!(find_moved(&state.0, &here, kept.stamps)?.is_none());
    write_recovery(&file, &kept)?;
    std::fs::write(file.with_file_name("broken-0.ron"), "(path: ")?;

    let found = find_moved(&state.0, &here, kept.stamps)?;
    assert_eq!(found, Some((file.clone(), kept.clone())));

    let other_name = state.0.join("new/panel.shitae");
    assert!(find_moved(&state.0, &other_name, kept.stamps)?.is_none());
    let other_times = (Some(SystemTime::now()), None);
    assert!(find_moved(&state.0, &here, other_times)?.is_none());
    assert!(find_moved(&state.0, &here, (None, None))?.is_none());

    std::fs::create_dir_all(state.0.join("old"))?;
    std::fs::write(&old, "still here")?;
    assert!(find_moved(&state.0, &here, kept.stamps)?.is_none());
    Ok(())
}
