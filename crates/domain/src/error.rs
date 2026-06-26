use thiserror::Error;

#[derive(Debug, Error)]
pub enum DomainError {
    #[error("subtitle index out of bounds: {index}")]
    SubtitleIndexOutOfBounds { index: usize },
}

