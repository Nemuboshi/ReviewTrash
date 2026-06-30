mod commands;
pub mod contracts;
pub mod domain;
mod image_protocol;
pub mod services;
mod state;

use crate::state::AppState;

pub fn run() {
    #[allow(clippy::large_stack_frames)]
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState::default())
        .register_uri_scheme_protocol(image_protocol::SCHEME, image_protocol::handle)
        .invoke_handler(tauri::generate_handler![
            commands::project::current_project,
            commands::project::new_project,
            commands::project::open_project,
            commands::project::autosave_snapshot,
            commands::project::check_autosave_snapshot,
            commands::project::restore_autosave_snapshot,
            commands::subtitle::update_entry,
            commands::subtitle::save_subtitle,
            commands::review::set_current_index,
            commands::review::toggle_reviewed,
            commands::review::next_unreviewed,
            commands::review::next_modified,
            commands::replace::replace_current,
            commands::replace::replace_all,
            commands::replace::replace_current_view,
            commands::replace::replace_all_view,
            commands::images::match_image
        ])
        .run(tauri::generate_context!())
        .expect("error while running ReviewTrash");
}
