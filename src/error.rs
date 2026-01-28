use thiserror::Error;

#[derive(Error, Debug)]
pub enum TintsError {
    #[error("Invalid hex color: {0}")]
    InvalidHex(String),

    #[error("Invalid stop value: {0}. Valid stops are: 50, 100, 200, 300, 400, 500, 600, 700, 800, 900, 950")]
    InvalidStop(u16),

    #[error("Invalid lightness value: {0}. Must be between 0 and 100")]
    InvalidLightness(f64),

    #[error("JSON serialization error: {0}")]
    JsonError(#[from] serde_json::Error),
}

pub type Result<T> = std::result::Result<T, TintsError>;
