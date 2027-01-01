use thiserror::Error;

/// Unified backend error type for UmaHowa Core.
#[derive(Debug, Error)]
pub enum AppError {
    #[error("Database error: {0}")]
    Db(#[from] rusqlite::Error),

    #[error("Migration error: {0}")]
    Migration(#[from] rusqlite_migration::Error),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Base64 decode error: {0}")]
    Base64(#[from] base64::DecodeError),

    #[error("Binary race_scenario decode error: {0}")]
    BinaryDecode(String),

    #[error("Ingest validation error: {0}")]
    Ingest(String),

    #[error("HTTP / Sync error: {0}")]
    Http(#[from] reqwest::Error),

    #[error("Invalid catalog or dictionary data: {0}")]
    Catalog(String),

    #[error("Mutex lock poisoned: {0}")]
    Lock(String),

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Howa manager error: {0}")]
    Howa(String),
}

impl From<AppError> for String {
    fn from(err: AppError) -> Self {
        err.to_string()
    }
}

pub type AppResult<T> = Result<T, AppError>;
