#![allow(clippy::needless_pass_by_value)]

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use crate::contracts::ImageMatchView;
use tauri::State;

use crate::commands::error;
use crate::image_protocol;
use crate::state::{AppState, SessionState};

#[tauri::command]
pub fn match_image(
    index: usize,
    state: State<'_, AppState>,
) -> Result<ImageMatchView, crate::contracts::AppError> {
    let (result, cache_key) = {
        let session = state
            .session
            .lock()
            .map_err(|err| error("STATE_LOCK_FAILED", err))?;
        let document = session
            .document
            .as_ref()
            .ok_or_else(|| error("NO_SUBTITLE", "No subtitle is loaded."))?;
        let entry = document
            .dialogue_entries
            .get(index)
            .ok_or_else(|| error("INDEX_OUT_OF_BOUNDS", "Subtitle index is out of bounds."))?;
        (
            session.image_index.match_line(entry.index),
            image_cache_key(&session),
        )
    };
    let url = result
        .path
        .as_ref()
        .map(|_| image_protocol::url(index, &cache_key));
    Ok(ImageMatchView {
        path: None,
        url,
        expected_names: result.expected_names,
    })
}

fn image_cache_key(session: &SessionState) -> String {
    let mut hasher = DefaultHasher::new();
    session.project_path.hash(&mut hasher);
    session.ass_path.hash(&mut hasher);
    session.image_dir.hash(&mut hasher);
    format!("{:x}", hasher.finish())
}
