#![allow(clippy::needless_pass_by_value)]

use crate::contracts::ProjectView;
use crate::domain::navigation::{
    next_modified as find_next_modified, next_unreviewed as find_next_unreviewed,
};
use crate::services::project_file::{write_project, ProjectData};
use tauri::State;

use crate::commands::{current_view, error};
use crate::state::AppState;

#[tauri::command]
pub fn set_current_index(
    index: usize,
    state: State<'_, AppState>,
) -> Result<ProjectView, crate::contracts::AppError> {
    let view = {
        let mut session = state
            .session
            .lock()
            .map_err(|err| error("STATE_LOCK_FAILED", err))?;
        let total = session
            .document
            .as_ref()
            .map(|document| document.dialogue_entries.len())
            .ok_or_else(|| error("NO_SUBTITLE", "No subtitle is loaded."))?;
        if index >= total {
            return Err(error(
                "INDEX_OUT_OF_BOUNDS",
                "Subtitle index is out of bounds.",
            ));
        }
        session.current_index = index;
        let view = current_view(&session)?;
        drop(session);
        view
    };
    Ok(view)
}

#[tauri::command]
pub fn toggle_reviewed(
    state: State<'_, AppState>,
) -> Result<ProjectView, crate::contracts::AppError> {
    let view = {
        let mut session = state
            .session
            .lock()
            .map_err(|err| error("STATE_LOCK_FAILED", err))?;
        let index = session.current_index;
        if session.reviewed_indexes.contains(&index) {
            session.reviewed_indexes.remove(&index);
        } else {
            session.reviewed_indexes.insert(index);
        }
        let reviewed = session.reviewed_indexes.contains(&index);
        if let Some(document) = session.document.as_mut() {
            if let Some(entry) = document.dialogue_entries.get_mut(index) {
                entry.reviewed = reviewed;
            }
        }
        save_project_state(&session)?;
        let view = current_view(&session)?;
        drop(session);
        view
    };
    Ok(view)
}

#[tauri::command]
pub fn next_unreviewed(
    state: State<'_, AppState>,
) -> Result<ProjectView, crate::contracts::AppError> {
    let view = {
        let mut session = state
            .session
            .lock()
            .map_err(|err| error("STATE_LOCK_FAILED", err))?;
        let document = session
            .document
            .as_ref()
            .ok_or_else(|| error("NO_SUBTITLE", "No subtitle is loaded."))?;
        if let Some(index) = find_next_unreviewed(&document.dialogue_entries, session.current_index)
        {
            session.current_index = index;
        }
        let view = current_view(&session)?;
        drop(session);
        view
    };
    Ok(view)
}

fn save_project_state(
    session: &crate::state::SessionState,
) -> Result<(), crate::contracts::AppError> {
    if let (Some(project_path), Some(ass_path), Some(image_dir)) =
        (&session.project_path, &session.ass_path, &session.image_dir)
    {
        write_project(
            project_path,
            &ProjectData {
                ass_path: ass_path.clone(),
                image_dir: image_dir.clone(),
                reviewed_indexes: session.reviewed_indexes.iter().copied().collect(),
            },
        )
        .map_err(|err| error("PROJECT_WRITE_FAILED", err))?;
    }
    Ok(())
}

#[tauri::command]
pub fn next_modified(
    state: State<'_, AppState>,
) -> Result<ProjectView, crate::contracts::AppError> {
    let view = {
        let mut session = state
            .session
            .lock()
            .map_err(|err| error("STATE_LOCK_FAILED", err))?;
        let document = session
            .document
            .as_ref()
            .ok_or_else(|| error("NO_SUBTITLE", "No subtitle is loaded."))?;
        if let Some(index) = find_next_modified(&document.dialogue_entries, session.current_index) {
            session.current_index = index;
        }
        let view = current_view(&session)?;
        drop(session);
        view
    };
    Ok(view)
}
