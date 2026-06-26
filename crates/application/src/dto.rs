use review_trash_contracts::{AssEntryView, IssueView, ProjectView};
use review_trash_domain::subtitle::{AssDocument, AssEntry};

pub fn entry_to_view(entry: &AssEntry) -> AssEntryView {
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

pub fn project_view(
    project_path: Option<String>,
    ass_path: String,
    image_dir: String,
    document: &AssDocument,
    current_index: usize,
    reviewed_indexes: Vec<usize>,
    missing_count: usize,
) -> ProjectView {
    let parse_issues = document.issues.iter().map(|issue| IssueView {
        line_index: issue.line_index,
        row: None,
        kind: "parse".to_string(),
        message: issue.message.clone(),
    });

    ProjectView {
        project_path,
        ass_path,
        image_dir,
        entries: document.dialogue_entries.iter().map(entry_to_view).collect(),
        issues: parse_issues.collect(),
        current_index,
        reviewed_indexes,
        missing_count,
        dirty_count: document.dirty_count(),
    }
}

