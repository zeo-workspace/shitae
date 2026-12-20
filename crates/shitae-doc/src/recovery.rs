//! Unsaved edits kept outside the project, so an editor that dies does not take them along.
//! The file lives in a state directory, never beside the document: it must not show up in
//! the project's `git status` or wake the tools that watch it.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde::{Deserialize, Serialize};

use crate::edit::write_atomically;

/// When the document and its fixtures were last modified, as the editor knew them.
pub type FileStamps = (Option<SystemTime>, Option<SystemTime>);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecoveryRecord {
    /// The document these edits belong to, checked on read: file names carry only a hash.
    pub path: PathBuf,
    pub written: SystemTime,
    /// The files the edits were made on; different ones now mean someone changed them since.
    pub stamps: FileStamps,
    /// The editor already knew of an outside change it had not applied.
    pub conflict: bool,
    /// Both as RON text, so each format's own version check runs on the way back.
    pub document: String,
    pub fixtures: Option<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum RecoveryError {
    #[error("{0}: {1}")]
    Io(PathBuf, #[source] std::io::Error),
    #[error("{0}: {1}")]
    Ron(PathBuf, #[source] ron::Error),
    #[error("{0} holds edits of another document: {1}")]
    OtherDocument(PathBuf, PathBuf),
}

/// FNV-1a, 64 bits. Not `DefaultHasher`: its result may change with the Rust release, which
/// would lose every recovery file on a toolchain update.
fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// Where the unsaved edits of `document` (an absolute path) are kept under `state_dir`.
pub fn recovery_path(state_dir: &Path, document: &Path) -> PathBuf {
    let stem = document
        .file_stem()
        .map_or("document".into(), |stem| stem.to_string_lossy());
    let hash = fnv1a(document.as_os_str().as_encoded_bytes());
    state_dir
        .join("shitae/recovery")
        .join(format!("{stem}-{hash:016x}.ron"))
}

pub fn write_recovery(file: &Path, record: &RecoveryRecord) -> Result<(), RecoveryError> {
    let io = |error| RecoveryError::Io(file.to_owned(), error);
    let text = ron::to_string(record).map_err(|error| RecoveryError::Ron(file.into(), error))?;
    if let Some(directory) = file.parent() {
        std::fs::create_dir_all(directory).map_err(io)?;
    }
    write_atomically(file, &text).map_err(io)
}

/// The edits kept for `document`; `None` when there are none.
pub fn read_recovery(
    file: &Path,
    document: &Path,
) -> Result<Option<RecoveryRecord>, RecoveryError> {
    let text = match std::fs::read_to_string(file) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(RecoveryError::Io(file.to_owned(), error)),
    };
    let record: RecoveryRecord =
        ron::from_str(&text).map_err(|error| RecoveryError::Ron(file.to_owned(), error.into()))?;
    if record.path != document {
        return Err(RecoveryError::OtherDocument(file.to_owned(), record.path));
    }
    Ok(Some(record))
}

/// The edits kept for a copy of `document` that has since moved here: same file name, same
/// modification times (a move keeps them), and no document at the path they were made on.
/// Returns the file that holds them. Anything unreadable is passed over: it belongs to a
/// document nobody asked about.
pub fn find_moved(
    state_dir: &Path,
    document: &Path,
    stamps: FileStamps,
) -> Result<Option<(PathBuf, RecoveryRecord)>, RecoveryError> {
    // Without a time there is nothing to tell this document from another of the same name.
    if stamps.0.is_none() {
        return Ok(None);
    }
    let directory = state_dir.join("shitae/recovery");
    let entries = match std::fs::read_dir(&directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(RecoveryError::Io(directory, error)),
    };
    let mut newest: Option<(PathBuf, RecoveryRecord)> = None;
    for file in entries.filter_map(|entry| entry.ok().map(|entry| entry.path())) {
        if file.extension().is_none_or(|extension| extension != "ron") {
            continue;
        }
        let Some(record) = std::fs::read_to_string(&file)
            .ok()
            .and_then(|text| ron::from_str::<RecoveryRecord>(&text).ok())
        else {
            continue;
        };
        let moved_here = record.path.file_name() == document.file_name()
            && record.stamps == stamps
            && matches!(record.path.try_exists(), Ok(false));
        let newer = newest
            .as_ref()
            .is_none_or(|(_, best)| record.written > best.written);
        if moved_here && newer {
            newest = Some((file, record));
        }
    }
    Ok(newest)
}

pub fn remove_recovery(file: &Path) -> Result<(), RecoveryError> {
    match std::fs::remove_file(file) {
        Err(error) if error.kind() != ErrorKind::NotFound => {
            Err(RecoveryError::Io(file.to_owned(), error))
        }
        _ => Ok(()),
    }
}
