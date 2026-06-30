#![allow(clippy::needless_pass_by_value)]

use crate::contracts::{ProjectView, SaveSubtitleResponse, UpdateEntryRequest};
use crate::services::ass::save_ass_with_backup;
use crate::services::project_file::{write_project, ProjectData};
use tauri::State;

use crate::commands::{current_view, error};
use crate::state::AppState;

#[tauri::command]
pub fn update_entry(
    request: UpdateEntryRequest,
    state: State<'_, AppState>,
) -> Result<ProjectView, crate::contracts::AppError> {
    let view = {
        let mut session = state
            .session
            .lock()
            .map_err(|err| error("STATE_LOCK_FAILED", err))?;
        let document = session
            .document
            .as_mut()
            .ok_or_else(|| error("NO_SUBTITLE", "No subtitle is loaded."))?;
        document
            .update_entry(request.index, request.text)
            .map_err(|err| error("SUBTITLE_UPDATE_FAILED", err))?;
        let view = current_view(&session)?;
        drop(session);
        view
    };
    Ok(view)
}

#[tauri::command]
pub fn save_subtitle(
    state: State<'_, AppState>,
) -> Result<SaveSubtitleResponse, crate::contracts::AppError> {
    let (backup_path, project_data) = {
        let mut session = state
            .session
            .lock()
            .map_err(|err| error("STATE_LOCK_FAILED", err))?;
        let backup_path = {
            let document = session
                .document
                .as_mut()
                .ok_or_else(|| error("NO_SUBTITLE", "No subtitle is loaded."))?;
            save_ass_with_backup(document).map_err(|err| error("SUBTITLE_SAVE_FAILED", err))?
        };

        let project_data = if let (Some(project_path), Some(ass_path), Some(image_dir)) =
            (&session.project_path, &session.ass_path, &session.image_dir)
        {
            Some((
                project_path.clone(),
                ProjectData {
                    ass_path: ass_path.clone(),
                    image_dir: image_dir.clone(),
                    reviewed_indexes: session.reviewed_indexes.iter().copied().collect(),
                },
            ))
        } else {
            None
        };
        (backup_path, project_data)
    };

    if let Some((project_path, project_data)) = project_data {
        write_project(&project_path, &project_data)
            .map_err(|err| error("PROJECT_WRITE_FAILED", err))?;
    }

    Ok(SaveSubtitleResponse {
        backup_path: backup_path.to_string_lossy().to_string(),
    })
}
