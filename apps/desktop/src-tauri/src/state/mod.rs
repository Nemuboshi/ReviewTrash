use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Mutex;

use review_trash_domain::subtitle::AssDocument;
use review_trash_infrastructure::image_index::ImageIndex;

#[derive(Debug, Default)]
pub struct AppState {
    pub session: Mutex<SessionState>,
}

#[derive(Debug, Default)]
pub struct SessionState {
    pub project_path: Option<PathBuf>,
    pub ass_path: Option<PathBuf>,
    pub image_dir: Option<PathBuf>,
    pub current_index: usize,
    pub reviewed_indexes: BTreeSet<usize>,
    pub document: Option<AssDocument>,
    pub image_index: ImageIndex,
}

