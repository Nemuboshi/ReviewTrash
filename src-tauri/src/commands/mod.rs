pub mod images;
pub mod project;
pub mod replace;
pub mod review;
pub mod subtitle;

use crate::contracts::{AppError, AssEntryView, IssueView, ProjectView};
use crate::domain::subtitle::{AssDocument, AssEntry};
use crate::services::image_index::ImageIndex;
use crate::state::SessionState;

#[allow(clippy::needless_pass_by_value)]
fn error(code: &str, message: impl ToString) -> AppError {
    AppError::new(code, message.to_string())
}

fn current_view(session: &SessionState) -> Result<ProjectView, AppError> {
    let document = session
        .document
        .as_ref()
        .ok_or_else(|| error("NO_SUBTITLE", "No subtitle is loaded."))?;
    let ass_path = session.ass_path.as_ref().map_or_else(
        || document.path.clone(),
        |path| path.to_string_lossy().to_string(),
    );
    let image_dir = session
        .image_dir
        .as_ref()
        .map(|path| path.to_string_lossy().to_string())
        .unwrap_or_default();

    Ok(project_view(
        session
            .project_path
            .as_ref()
            .map(|path| path.to_string_lossy().to_string()),
        ass_path,
        image_dir,
        document,
        session.current_index,
        session.reviewed_indexes.iter().copied().collect(),
        &session.image_index,
    ))
}

fn entry_to_view(entry: &AssEntry) -> AssEntryView {
    AssEntryView {
        index: entry.index,
        line_index: entry.line_index,
        start: entry.start.clone(),
        end: entry.end.clone(),
        text_original: entry.text_original.clone(),
        text_current: entry.text_current.clone(),
        dirty: entry.dirty,
        reviewed: entry.reviewed,
    }
}

fn project_view(
    project_path: Option<String>,
    ass_path: String,
    image_dir: String,
    document: &AssDocument,
    current_index: usize,
    reviewed_indexes: Vec<usize>,
    image_index: &ImageIndex,
) -> ProjectView {
    let parse_issues = document.issues.iter().map(|issue| IssueView {
        line_index: issue.line_index,
        row: None,
        kind: "parse".to_string(),
        message: issue.message.clone(),
    });
    let missing_image_issues: Vec<IssueView> = document
        .dialogue_entries
        .iter()
        .enumerate()
        .filter_map(|(row, entry)| {
            let result = image_index.match_line(entry.index);
            result.path.is_none().then(|| IssueView {
                line_index: entry.line_index,
                row: Some(row),
                kind: "missing".to_string(),
                message: format!(
                    "Row {} has no matching image. Expected: {}",
                    entry.index,
                    result.expected_names.join(", ")
                ),
            })
        })
        .collect();
    let missing_count = missing_image_issues.len();
    let issues = parse_issues.chain(missing_image_issues).collect();

    ProjectView {
        project_path,
        ass_path,
        image_dir,
        entries: document
            .dialogue_entries
            .iter()
            .map(entry_to_view)
            .collect(),
        issues,
        current_index,
        reviewed_indexes,
        missing_count,
        dirty_count: document.dirty_count(),
    }
}
