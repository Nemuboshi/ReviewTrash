use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::domain::subtitle::AssDocument;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionSnapshot {
    pub entries: Vec<String>,
    pub reviewed_indexes: Vec<usize>,
    pub current_index: usize,
}

#[derive(Debug, Error)]
pub enum AutosaveError {
    #[error("autosave IO failed: {0}")]
    Io(#[from] io::Error),
    #[error("autosave JSON failed: {0}")]
    Json(#[from] serde_json::Error),
}

#[must_use]
pub fn snapshot_path_for(ass_path: impl AsRef<Path>) -> PathBuf {
    let path = ass_path.as_ref();
    let suffix = path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default();
    path.with_extension(format!("{suffix}.autosave.json"))
}

/// Writes an autosave snapshot for the current subtitle session.
///
/// # Errors
///
/// Returns [`AutosaveError`] when serialization or file writing fails.
pub fn write_snapshot(
    document: &AssDocument,
    reviewed_indexes: &[usize],
    current_index: usize,
) -> Result<PathBuf, AutosaveError> {
    let path = snapshot_path_for(&document.path);
    let snapshot = SessionSnapshot {
        entries: document
            .dialogue_entries
            .iter()
            .map(|entry| entry.text_current.clone())
            .collect(),
        reviewed_indexes: reviewed_indexes.to_vec(),
        current_index,
    };
    fs::write(&path, serde_json::to_string_pretty(&snapshot)?)?;
    Ok(path)
}

/// Reads an autosave snapshot if one exists.
///
/// # Errors
///
/// Returns [`AutosaveError`] when the snapshot file cannot be read or parsed.
pub fn read_snapshot(ass_path: impl AsRef<Path>) -> Result<Option<SessionSnapshot>, AutosaveError> {
    let path = snapshot_path_for(ass_path);
    if !path.exists() {
        return Ok(None);
    }
    let snapshot = serde_json::from_str(&fs::read_to_string(path)?)?;
    Ok(Some(snapshot))
}

/// Deletes the autosave snapshot if it exists.
///
/// # Errors
///
/// Returns [`AutosaveError`] when removing the snapshot file fails.
pub fn clear_snapshot(ass_path: impl AsRef<Path>) -> Result<(), AutosaveError> {
    let path = snapshot_path_for(ass_path);
    if path.exists() {
        fs::remove_file(path)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_write_read_clear() {
        let tmpdir = tempfile::tempdir().unwrap();
        let ass_path = tmpdir.path().join("demo.ass");
        fs::write(
            &ass_path,
            "Dialogue: 0,0:00:01.00,0:00:03.00,Default,,0,0,0,,Hello\n",
        )
        .unwrap();
        let mut document = test_load_ass_document(&ass_path);
        document.update_entry(0, "Hello Updated").unwrap();

        let snapshot_path = write_snapshot(&document, &[0], 0).unwrap();
        assert!(snapshot_path.exists());

        let snapshot = read_snapshot(&ass_path).unwrap().unwrap();
        assert_eq!(0, snapshot.current_index);
        assert_eq!(vec![0], snapshot.reviewed_indexes);
        assert_eq!("Hello Updated", snapshot.entries[0]);

        clear_snapshot(&ass_path).unwrap();
        assert!(!snapshot_path.exists());
    }

    fn test_load_ass_document(path: &Path) -> AssDocument {
        crate::services::ass::load_ass_document(path).unwrap()
    }
}
