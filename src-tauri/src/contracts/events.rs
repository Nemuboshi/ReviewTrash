use serde::{Deserialize, Serialize};
use specta::Type;
use ts_rs::TS;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, TS)]
#[ts(export, export_to = "../../contracts/bindings/")]
pub struct StatusEvent {
    pub message: String,
}

pub const STATUS_EVENT: &str = "review-trash://status";
