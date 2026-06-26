use review_trash_contracts::ImageMatchView;
use tauri::State;

use crate::commands::error;
use crate::state::AppState;

#[tauri::command]
pub fn match_image(index: usize, state: State<'_, AppState>) -> Result<ImageMatchView, review_trash_contracts::AppError> {
    let session = state.session.lock().map_err(|err| error("STATE_LOCK_FAILED", err))?;
    let document = session
        .document
        .as_ref()
        .ok_or_else(|| error("NO_SUBTITLE", "No subtitle is loaded."))?;
    let entry = document
        .dialogue_entries
        .get(index)
        .ok_or_else(|| error("INDEX_OUT_OF_BOUNDS", "Subtitle index is out of bounds."))?;
    let result = session.image_index.match_line(entry.index);
    Ok(ImageMatchView {
        path: result.path,
        expected_names: result.expected_names,
    })
}
