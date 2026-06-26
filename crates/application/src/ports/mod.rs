use std::path::{Path, PathBuf};

use review_trash_domain::subtitle::AssDocument;

pub trait SubtitleRepository {
    type Error;

    fn load(&self, path: &Path) -> Result<AssDocument, Self::Error>;
    fn save_with_backup(&self, document: &mut AssDocument) -> Result<PathBuf, Self::Error>;
}

pub trait ImageIndexPort {
    type Error;

    fn set_directory(&mut self, path: &Path) -> Result<(), Self::Error>;
    fn count_missing(&self, total_rows: usize) -> usize;
}

