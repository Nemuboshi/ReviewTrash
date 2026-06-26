use review_trash_contracts::{ProjectView, SaveSubtitleResponse, UpdateEntryRequest};
use review_trash_infrastructure::ass::save_ass_with_backup;
use review_trash_infrastructure::project_file::{write_project, ProjectData};
use tauri::State;

use crate::commands::{current_view, error};
use crate::state::AppState;

#[tauri::command]
pub fn update_entry(request: UpdateEntryRequest, state: State<'_, AppState>) -> Result<ProjectView, review_trash_contracts::AppError> {
    let mut session = state.session.lock().map_err(|err| error("STATE_LOCK_FAILED", err))?;
    let document = session
        .document
        .as_mut()
        .ok_or_else(|| error("NO_SUBTITLE", "No subtitle is loaded."))?;
    document
        .update_entry(request.index, request.text)
        .map_err(|err| error("SUBTITLE_UPDATE_FAILED", err))?;
    current_view(&session)
}

#[tauri::command]
pub fn save_subtitle(state: State<'_, AppState>) -> Result<SaveSubtitleResponse, review_trash_contracts::AppError> {
    let mut session = state.session.lock().map_err(|err| error("STATE_LOCK_FAILED", err))?;
    let backup_path = {
        let document = session
            .document
            .as_mut()
            .ok_or_else(|| error("NO_SUBTITLE", "No subtitle is loaded."))?;
        save_ass_with_backup(document).map_err(|err| error("SUBTITLE_SAVE_FAILED", err))?
    };

    if let (Some(project_path), Some(ass_path), Some(image_dir)) = (&session.project_path, &session.ass_path, &session.image_dir) {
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

    Ok(SaveSubtitleResponse {
        backup_path: backup_path.to_string_lossy().to_string(),
    })
}

