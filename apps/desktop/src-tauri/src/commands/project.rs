use std::path::PathBuf;

use review_trash_contracts::{AutosaveSnapshotView, NewProjectRequest, OpenProjectRequest, ProjectView};
use review_trash_infrastructure::autosave::{read_snapshot, write_snapshot};
use review_trash_infrastructure::ass::load_ass_document;
use review_trash_infrastructure::project_file::{build_project_path, read_project, write_project, ProjectData};
use tauri::State;

use crate::commands::{current_view, error};
use crate::state::AppState;

#[tauri::command]
pub fn current_project(state: State<'_, AppState>) -> Result<ProjectView, review_trash_contracts::AppError> {
    let session = state.session.lock().map_err(|err| error("STATE_LOCK_FAILED", err))?;
    current_view(&session)
}

#[tauri::command]
pub fn new_project(request: NewProjectRequest, state: State<'_, AppState>) -> Result<ProjectView, review_trash_contracts::AppError> {
    let ass_path = PathBuf::from(request.ass_path);
    let image_dir = PathBuf::from(request.image_dir);
    let project_dir = PathBuf::from(request.project_dir);
    let project_path = build_project_path(&ass_path, &project_dir);

    let document = load_ass_document(&ass_path).map_err(|err| error("ASS_LOAD_FAILED", err))?;
    let mut session = state.session.lock().map_err(|err| error("STATE_LOCK_FAILED", err))?;
    session.project_path = Some(project_path.clone());
    session.ass_path = Some(ass_path.clone());
    session.image_dir = Some(image_dir.clone());
    session.current_index = 0;
    session.reviewed_indexes.clear();
    session.document = Some(document);
    session
        .image_index
        .set_directory(&image_dir)
        .map_err(|err| error("IMAGE_INDEX_FAILED", err))?;

    write_project(
        &project_path,
        &ProjectData {
            ass_path,
            image_dir,
            reviewed_indexes: Vec::new(),
        },
    )
    .map_err(|err| error("PROJECT_WRITE_FAILED", err))?;

    current_view(&session)
}

#[tauri::command]
pub fn autosave_snapshot(state: State<'_, AppState>) -> Result<(), review_trash_contracts::AppError> {
    let session = state.session.lock().map_err(|err| error("STATE_LOCK_FAILED", err))?;
    let document = session
        .document
        .as_ref()
        .ok_or_else(|| error("NO_SUBTITLE", "No subtitle is loaded."))?;
    let reviewed_indexes: Vec<usize> = session.reviewed_indexes.iter().copied().collect();
    write_snapshot(document, &reviewed_indexes, session.current_index)
        .map_err(|err| error("AUTOSAVE_FAILED", err))?;
    Ok(())
}

#[tauri::command]
pub fn check_autosave_snapshot(state: State<'_, AppState>) -> Result<Option<AutosaveSnapshotView>, review_trash_contracts::AppError> {
    let session = state.session.lock().map_err(|err| error("STATE_LOCK_FAILED", err))?;
    let ass_path = session
        .ass_path
        .as_ref()
        .ok_or_else(|| error("NO_SUBTITLE", "No subtitle is loaded."))?;
    let snapshot = read_snapshot(ass_path).map_err(|err| error("AUTOSAVE_READ_FAILED", err))?;
    Ok(snapshot.map(|snapshot| AutosaveSnapshotView {
        entries: snapshot.entries,
        reviewed_indexes: snapshot.reviewed_indexes,
        current_index: snapshot.current_index,
    }))
}

#[tauri::command]
pub fn restore_autosave_snapshot(state: State<'_, AppState>) -> Result<ProjectView, review_trash_contracts::AppError> {
    let mut session = state.session.lock().map_err(|err| error("STATE_LOCK_FAILED", err))?;
    let ass_path = session
        .ass_path
        .as_ref()
        .ok_or_else(|| error("NO_SUBTITLE", "No subtitle is loaded."))?
        .clone();
    let snapshot = read_snapshot(&ass_path)
        .map_err(|err| error("AUTOSAVE_READ_FAILED", err))?
        .ok_or_else(|| error("AUTOSAVE_NOT_FOUND", "Autosave snapshot does not exist."))?;

    let reviewed_indexes = snapshot.reviewed_indexes;
    let current_index = snapshot.current_index;
    let total_entries = {
        let document = session
            .document
            .as_mut()
            .ok_or_else(|| error("NO_SUBTITLE", "No subtitle is loaded."))?;
        for (index, text) in snapshot.entries.into_iter().enumerate() {
            if index < document.dialogue_entries.len() {
                document
                    .update_entry(index, text)
                    .map_err(|err| error("SUBTITLE_UPDATE_FAILED", err))?;
            }
        }
        document.dialogue_entries.len()
    };

    session.reviewed_indexes = reviewed_indexes.iter().copied().collect();
    let reviewed_indexes = session.reviewed_indexes.clone();
    if let Some(document) = session.document.as_mut() {
        for (index, entry) in document.dialogue_entries.iter_mut().enumerate() {
            entry.reviewed = reviewed_indexes.contains(&index);
        }
    }
    session.current_index = current_index.min(total_entries.saturating_sub(1));

    current_view(&session)
}

#[tauri::command]
pub fn open_project(request: OpenProjectRequest, state: State<'_, AppState>) -> Result<ProjectView, review_trash_contracts::AppError> {
    let project_path = PathBuf::from(request.project_path);
    let project = read_project(&project_path)
        .map_err(|err| error("PROJECT_READ_FAILED", err))?
        .ok_or_else(|| error("PROJECT_NOT_FOUND", "Project file does not exist."))?;
    let mut document = load_ass_document(&project.ass_path).map_err(|err| error("ASS_LOAD_FAILED", err))?;

    for index in &project.reviewed_indexes {
        if let Some(entry) = document.dialogue_entries.get_mut(*index) {
            entry.reviewed = true;
        }
    }

    let mut session = state.session.lock().map_err(|err| error("STATE_LOCK_FAILED", err))?;
    session.project_path = Some(project_path);
    session.ass_path = Some(project.ass_path);
    session.image_dir = Some(project.image_dir.clone());
    session.current_index = 0;
    session.reviewed_indexes = project.reviewed_indexes.into_iter().collect();
    session.document = Some(document);
    session
        .image_index
        .set_directory(&project.image_dir)
        .map_err(|err| error("IMAGE_INDEX_FAILED", err))?;

    current_view(&session)
}
