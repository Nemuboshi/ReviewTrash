use review_trash_application::usecases::replace::{replace_all as replace_all_usecase, replace_current as replace_current_usecase};
use review_trash_contracts::{ProjectView, ReplaceRequest, ReplaceResponse};
use tauri::State;

use crate::commands::{current_view, error};
use crate::state::AppState;

#[tauri::command]
pub fn replace_current(request: ReplaceRequest, state: State<'_, AppState>) -> Result<ReplaceResponse, review_trash_contracts::AppError> {
    let mut session = state.session.lock().map_err(|err| error("STATE_LOCK_FAILED", err))?;
    let current_index = session.current_index;
    let document = session
        .document
        .as_mut()
        .ok_or_else(|| error("NO_SUBTITLE", "No subtitle is loaded."))?;
    Ok(replace_current_usecase(
        document,
        current_index,
        &request.find_text,
        &request.replace_text,
    ))
}

#[tauri::command]
pub fn replace_all(request: ReplaceRequest, state: State<'_, AppState>) -> Result<ReplaceResponse, review_trash_contracts::AppError> {
    let mut session = state.session.lock().map_err(|err| error("STATE_LOCK_FAILED", err))?;
    let document = session
        .document
        .as_mut()
        .ok_or_else(|| error("NO_SUBTITLE", "No subtitle is loaded."))?;
    Ok(replace_all_usecase(document, &request.find_text, &request.replace_text))
}

#[tauri::command]
pub fn replace_current_view(request: ReplaceRequest, state: State<'_, AppState>) -> Result<ProjectView, review_trash_contracts::AppError> {
    let mut session = state.session.lock().map_err(|err| error("STATE_LOCK_FAILED", err))?;
    let current_index = session.current_index;
    let document = session
        .document
        .as_mut()
        .ok_or_else(|| error("NO_SUBTITLE", "No subtitle is loaded."))?;
    let _ = replace_current_usecase(document, current_index, &request.find_text, &request.replace_text);
    current_view(&session)
}

#[tauri::command]
pub fn replace_all_view(request: ReplaceRequest, state: State<'_, AppState>) -> Result<ProjectView, review_trash_contracts::AppError> {
    let mut session = state.session.lock().map_err(|err| error("STATE_LOCK_FAILED", err))?;
    let document = session
        .document
        .as_mut()
        .ok_or_else(|| error("NO_SUBTITLE", "No subtitle is loaded."))?;
    let _ = replace_all_usecase(document, &request.find_text, &request.replace_text);
    current_view(&session)
}
