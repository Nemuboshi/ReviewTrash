use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::domain::subtitle::AssDocument;
use chrono::Local;
use encoding_rs::{GB18030, SHIFT_JIS, UTF_8};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AssIoError {
    #[error("failed to read ASS file: {0}")]
    Read(#[from] io::Error),
    #[error("failed to decode ASS file")]
    Decode,
    #[error("failed to update subtitle: {0}")]
    Domain(#[from] crate::domain::DomainError),
}

/// Loads an ASS document from disk using the supported encoding fallbacks.
///
/// # Errors
///
/// Returns [`AssIoError`] when the file cannot be read, cannot be decoded, or
/// cannot be converted into a domain document.
pub fn load_ass_document(path: impl AsRef<Path>) -> Result<AssDocument, AssIoError> {
    let path = path.as_ref();
    let bytes = fs::read(path)?;
    let (content, encoding) = decode_with_fallback(&bytes).ok_or(AssIoError::Decode)?;
    Ok(AssDocument::new(path.to_string_lossy(), encoding, &content))
}

/// Saves an ASS document and creates a timestamped backup beside it.
///
/// # Errors
///
/// Returns [`AssIoError`] when backup creation or writing the rendered subtitle
/// content fails.
pub fn save_ass_with_backup(document: &mut AssDocument) -> Result<PathBuf, AssIoError> {
    let path = PathBuf::from(&document.path);
    let stamp = Local::now().format("%Y%m%d-%H%M%S");
    let file_name = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("subtitle.ass");
    let backup_path = path.with_file_name(format!("{file_name}.{stamp}.bak"));

    fs::copy(&path, &backup_path)?;
    fs::write(&path, document.rendered_lines().join(""))?;
    document.mark_clean();
    Ok(backup_path)
}

fn decode_with_fallback(bytes: &[u8]) -> Option<(String, &'static str)> {
    for (encoding, name) in [(UTF_8, "utf-8"), (SHIFT_JIS, "cp932"), (GB18030, "gb18030")] {
        let (content, _, had_errors) = encoding.decode(bytes);
        if !had_errors {
            return Some((content.into_owned(), name));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_creates_timestamped_backup() {
        let tmpdir = tempfile::tempdir().unwrap();
        let ass_path = tmpdir.path().join("demo.ass");
        fs::write(
            &ass_path,
            "Dialogue: 0,0:00:01.00,0:00:03.00,Default,,0,0,0,,Hello\n",
        )
        .unwrap();
        let mut document = load_ass_document(&ass_path).unwrap();
        document.update_entry(0, "Hello Updated").unwrap();

        let backup_path = save_ass_with_backup(&mut document).unwrap();

        assert!(backup_path.exists());
        assert!(backup_path
            .file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("demo.ass."));
        assert!(backup_path
            .file_name()
            .unwrap()
            .to_string_lossy()
            .ends_with(".bak"));
    }
}
