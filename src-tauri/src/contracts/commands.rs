use serde::{Deserialize, Serialize};
use specta::Type;
use ts_rs::TS;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, TS)]
#[ts(export, export_to = "../../contracts/bindings/")]
pub struct AssEntryView {
    pub index: usize,
    pub line_index: usize,
    pub start: String,
    pub end: String,
    pub text_original: String,
    pub text_current: String,
    pub dirty: bool,
    pub reviewed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, TS)]
#[ts(export, export_to = "../../contracts/bindings/")]
pub struct IssueView {
    pub line_index: usize,
    pub row: Option<usize>,
    pub kind: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, TS)]
#[ts(export, export_to = "../../contracts/bindings/")]
pub struct ProjectView {
    pub project_path: Option<String>,
    pub ass_path: String,
    pub image_dir: String,
    pub entries: Vec<AssEntryView>,
    pub issues: Vec<IssueView>,
    pub current_index: usize,
    pub reviewed_indexes: Vec<usize>,
    pub missing_count: usize,
    pub dirty_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, TS)]
#[ts(export, export_to = "../../contracts/bindings/")]
pub struct NewProjectRequest {
    pub ass_path: String,
    pub image_dir: String,
    pub project_dir: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, TS)]
#[ts(export, export_to = "../../contracts/bindings/")]
pub struct OpenProjectRequest {
    pub project_path: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, TS)]
#[ts(export, export_to = "../../contracts/bindings/")]
pub struct UpdateEntryRequest {
    pub index: usize,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, TS)]
#[ts(export, export_to = "../../contracts/bindings/")]
pub struct ReplaceRequest {
    pub find_text: String,
    pub replace_text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, TS)]
#[ts(export, export_to = "../../contracts/bindings/")]
pub struct ReplaceResponse {
    pub changed_rows: usize,
    pub replace_hits: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, TS)]
#[ts(export, export_to = "../../contracts/bindings/")]
pub struct SaveSubtitleResponse {
    pub backup_path: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, TS)]
#[ts(export, export_to = "../../contracts/bindings/")]
pub struct ImageMatchView {
    pub path: Option<String>,
    pub url: Option<String>,
    pub expected_names: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, TS)]
#[ts(export, export_to = "../../contracts/bindings/")]
pub struct AutosaveSnapshotView {
    pub entries: Vec<String>,
    pub reviewed_indexes: Vec<usize>,
    pub current_index: usize,
}
