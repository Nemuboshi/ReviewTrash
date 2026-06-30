#![allow(clippy::needless_pass_by_value)]

use crate::contracts::{ProjectView, ReplaceRequest, ReplaceResponse};
use crate::domain::replace::{
    replace_all as replace_all_usecase, replace_current as replace_current_usecase,
};
use tauri::State;

use crate::commands::{current_view, error};
use crate::state::AppState;

#[tauri::command]
pub fn replace_current(
    request: ReplaceRequest,
    state: State<'_, AppState>,
) -> Result<ReplaceResponse, crate::contracts::AppError> {
    let response = {
        let mut session = state
            .session
            .lock()
            .map_err(|err| error("STATE_LOCK_FAILED", err))?;
        let current_index = session.current_index;
        let document = session
            .document
            .as_mut()
            .ok_or_else(|| error("NO_SUBTITLE", "No subtitle is loaded."))?;
        let response = replace_current_usecase(
            document,
            current_index,
            &request.find_text,
            &request.replace_text,
        );
        drop(session);
        response
    };
    Ok(response)
}

#[tauri::command]
pub fn replace_all(
    request: ReplaceRequest,
    state: State<'_, AppState>,
) -> Result<ReplaceResponse, crate::contracts::AppError> {
    let response = {
        let mut session = state
            .session
            .lock()
            .map_err(|err| error("STATE_LOCK_FAILED", err))?;
        let document = session
            .document
            .as_mut()
            .ok_or_else(|| error("NO_SUBTITLE", "No subtitle is loaded."))?;
        let response = replace_all_usecase(document, &request.find_text, &request.replace_text);
        drop(session);
        response
    };
    Ok(response)
}

#[tauri::command]
pub fn replace_current_view(
    request: ReplaceRequest,
    state: State<'_, AppState>,
) -> Result<ProjectView, crate::contracts::AppError> {
    let view = {
        let mut session = state
            .session
            .lock()
            .map_err(|err| error("STATE_LOCK_FAILED", err))?;
        let current_index = session.current_index;
        let document = session
            .document
            .as_mut()
            .ok_or_else(|| error("NO_SUBTITLE", "No subtitle is loaded."))?;
        let _ = replace_current_usecase(
            document,
            current_index,
            &request.find_text,
            &request.replace_text,
        );
        let view = current_view(&session)?;
        drop(session);
        view
    };
    Ok(view)
}

#[tauri::command]
pub fn replace_all_view(
    request: ReplaceRequest,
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
        let _ = replace_all_usecase(document, &request.find_text, &request.replace_text);
        let view = current_view(&session)?;
        drop(session);
        view
    };
    Ok(view)
}
