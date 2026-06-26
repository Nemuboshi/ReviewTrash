pub mod images;
pub mod project;
pub mod replace;
pub mod review;
pub mod subtitle;

use review_trash_application::dto::project_view;
use review_trash_contracts::{AppError, IssueView, ProjectView};
use review_trash_domain::subtitle::AssDocument;
use review_trash_infrastructure::image_index::ImageIndex;

use crate::state::SessionState;

fn error(code: &str, message: impl ToString) -> AppError {
    AppError::new(code, message.to_string())
}

fn current_view(session: &SessionState) -> Result<ProjectView, AppError> {
    let document = session
        .document
        .as_ref()
        .ok_or_else(|| error("NO_SUBTITLE", "No subtitle is loaded."))?;
    let ass_path = session
        .ass_path
        .as_ref()
        .map(|path| path.to_string_lossy().to_string())
        .unwrap_or_else(|| document.path.clone());
    let image_dir = session
        .image_dir
        .as_ref()
        .map(|path| path.to_string_lossy().to_string())
        .unwrap_or_default();

    let mut view = project_view(
        session
            .project_path
            .as_ref()
            .map(|path| path.to_string_lossy().to_string()),
        ass_path,
        image_dir,
        document,
        session.current_index,
        session.reviewed_indexes.iter().copied().collect(),
        missing_count(document, &session.image_index),
    );
    view.issues.extend(missing_image_issues(document, &session.image_index));
    Ok(view)
}

fn missing_count(document: &AssDocument, image_index: &ImageIndex) -> usize {
    document
        .dialogue_entries
        .iter()
        .filter(|entry| image_index.match_line(entry.index).path.is_none())
        .count()
}

fn missing_image_issues(document: &AssDocument, image_index: &ImageIndex) -> Vec<IssueView> {
    document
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
        .collect()
}
