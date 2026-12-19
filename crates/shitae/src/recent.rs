//! The designs opened lately, newest first: one absolute path per line in the state directory.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use shitae_doc::edit::write_atomically;

const KEPT: usize = 8;

/// `$XDG_STATE_HOME`, or its default under the home directory.
pub fn state_dir() -> Option<PathBuf> {
    std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| std::env::home_dir().map(|home| home.join(".local/state")))
}

fn recent_file(state_dir: &Path) -> PathBuf {
    state_dir.join("shitae/recent")
}

/// The ones that still exist. No file yet means none.
pub fn read_recent(state_dir: &Path) -> std::io::Result<Vec<PathBuf>> {
    let text = match std::fs::read_to_string(recent_file(state_dir)) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    Ok(text
        .lines()
        .map(PathBuf::from)
        .filter(|path| path.is_file())
        .collect())
}

/// Puts `document` first. A path that is not UTF-8 or holds a line break is left out.
pub fn remember_recent(state_dir: &Path, document: &Path) -> std::io::Result<()> {
    let document = std::fs::canonicalize(document)?;
    let mut paths = read_recent(state_dir)?;
    paths.retain(|path| *path != document);
    paths.insert(0, document);
    let text: String = paths
        .iter()
        .filter_map(|path| path.to_str())
        .filter(|path| !path.contains('\n'))
        .take(KEPT)
        .map(|path| format!("{path}\n"))
        .collect();
    let file = recent_file(state_dir);
    if let Some(directory) = file.parent() {
        std::fs::create_dir_all(directory)?;
    }
    write_atomically(&file, &text)
}

#[cfg(test)]
mod tests {
    use super::{KEPT, read_recent, remember_recent};

    #[test]
    fn newest_first_without_repeats_or_missing_files() -> std::io::Result<()> {
        let root = std::env::temp_dir().join(format!("shitae-recent-{}", std::process::id()));
        std::fs::create_dir_all(&root)?;
        let root = std::fs::canonicalize(root)?;
        assert!(read_recent(&root)?.is_empty());
        let paths: Vec<_> = (0..KEPT + 2)
            .map(|index| root.join(format!("{index}.shitae")))
            .collect();
        for path in &paths {
            std::fs::write(path, "")?;
            remember_recent(&root, path)?;
        }
        remember_recent(&root, &paths[KEPT])?;
        let recent = read_recent(&root)?;
        assert_eq!(recent.len(), KEPT);
        assert_eq!(recent[..2], [paths[KEPT].clone(), paths[KEPT + 1].clone()]);
        std::fs::remove_file(&paths[KEPT])?;
        assert_eq!(read_recent(&root)?.len(), KEPT - 1);
        std::fs::remove_dir_all(&root)
    }
}
