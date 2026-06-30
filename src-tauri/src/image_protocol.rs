use std::fs;

use tauri::http::{header, Request, Response, StatusCode};
use tauri::{Manager, Runtime, UriSchemeContext};

use crate::state::AppState;

pub const SCHEME: &str = "review-trash-image";

pub fn url(index: usize, cache_key: &str) -> String {
    if cfg!(any(target_os = "windows", target_os = "android")) {
        format!("http://{SCHEME}.localhost/{index}?v={cache_key}")
    } else {
        format!("{SCHEME}://localhost/{index}?v={cache_key}")
    }
}

pub fn handle<R: Runtime>(
    ctx: UriSchemeContext<'_, R>,
    request: Request<Vec<u8>>,
) -> Response<Vec<u8>> {
    let Some(index) = parse_index(request.uri().path()) else {
        return text_response(StatusCode::BAD_REQUEST, "Invalid image index.");
    };

    let state = ctx.app_handle().state::<AppState>();
    let path = {
        let Ok(session) = state.session.lock() else {
            return text_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to lock app state.",
            );
        };
        let Some(document) = session.document.as_ref() else {
            return text_response(StatusCode::NOT_FOUND, "No subtitle is loaded.");
        };
        let Some(entry) = document.dialogue_entries.get(index) else {
            return text_response(StatusCode::NOT_FOUND, "Subtitle index is out of bounds.");
        };
        let result = session.image_index.match_line(entry.index);
        let Some(path) = result.path else {
            return text_response(StatusCode::NOT_FOUND, "No matching image found.");
        };
        path
    };

    match fs::read(path) {
        Ok(bytes) => image_response(bytes),
        Err(_) => text_response(StatusCode::NOT_FOUND, "Image could not be read."),
    }
}

fn parse_index(path: &str) -> Option<usize> {
    path.trim_start_matches('/').parse().ok()
}

fn image_response(bytes: Vec<u8>) -> Response<Vec<u8>> {
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "image/png")
        .header(header::CACHE_CONTROL, "private, max-age=30")
        .body(bytes)
        .expect("image protocol response should be valid")
}

fn text_response(status: StatusCode, message: &str) -> Response<Vec<u8>> {
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, "text/plain; charset=utf-8")
        .header(header::CACHE_CONTROL, "no-store")
        .body(message.as_bytes().to_vec())
        .expect("image protocol error response should be valid")
}
