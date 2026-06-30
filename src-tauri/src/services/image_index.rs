use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::domain::images::{expected_names, path_to_string, pick_candidate, ImageMatchResult};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ImageIndexError {
    #[error("image directory not found: {0}")]
    NotFound(String),
    #[error("failed to read image directory: {0}")]
    Io(#[from] io::Error),
}

#[derive(Debug, Clone, Default)]
pub struct ImageIndex {
    root: Option<PathBuf>,
    numeric_pngs: HashMap<usize, Vec<PathBuf>>,
}

impl ImageIndex {
    /// Rebuilds the image index from a directory.
    ///
    /// # Errors
    ///
    /// Returns [`ImageIndexError`] when the path is not a directory or cannot
    /// be read.
    pub fn set_directory(&mut self, path: impl AsRef<Path>) -> Result<(), ImageIndexError> {
        let root = path.as_ref();
        if !root.exists() || !root.is_dir() {
            return Err(ImageIndexError::NotFound(
                root.to_string_lossy().to_string(),
            ));
        }

        let mut numeric_pngs: HashMap<usize, Vec<PathBuf>> = HashMap::new();
        for entry in fs::read_dir(root)? {
            let path = entry?.path();
            if !path.is_file()
                || path
                    .extension()
                    .and_then(|value| value.to_str())
                    .map(str::to_ascii_lowercase)
                    != Some("png".to_string())
            {
                continue;
            }
            let Some(stem) = path.file_stem().and_then(|value| value.to_str()) else {
                continue;
            };
            let Ok(number) = stem.parse::<usize>() else {
                continue;
            };
            numeric_pngs.entry(number).or_default().push(path);
        }

        self.root = Some(root.to_path_buf());
        self.numeric_pngs = numeric_pngs;
        Ok(())
    }

    #[must_use]
    pub fn count_png_files(&self) -> usize {
        self.numeric_pngs.values().map(Vec::len).sum()
    }

    #[must_use]
    pub fn match_line(&self, line_number: usize) -> ImageMatchResult {
        let candidates = self
            .numeric_pngs
            .get(&line_number)
            .cloned()
            .unwrap_or_default();
        let path = pick_candidate(&candidates, line_number).map(|path| path_to_string(&path));
        ImageMatchResult {
            path,
            expected_names: expected_names(line_number),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indexes_numeric_png_files() {
        let tmpdir = tempfile::tempdir().unwrap();
        fs::write(tmpdir.path().join("1.png"), "").unwrap();
        fs::write(tmpdir.path().join("0001.png"), "").unwrap();
        fs::write(tmpdir.path().join("note.txt"), "").unwrap();

        let mut index = ImageIndex::default();
        index.set_directory(tmpdir.path()).unwrap();

        assert_eq!(2, index.count_png_files());
        assert!(index.match_line(1).path.unwrap().ends_with("1.png"));
    }
}
