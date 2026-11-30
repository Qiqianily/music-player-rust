#[derive(Debug, thiserror::Error)]
pub enum PlayerError {
    #[error("Network error: {0}")]
    NetworkError(String),

    #[error("Network error: {0}")]
    Network(#[from] reqwest::Error),

    #[error("Response data parsing error: {0}")]
    RespDataParsingError(String),

    #[error("Fetch error: {0}")]
    FetchError(String),
}

pub type PlayerResult<T> = anyhow::Result<T, PlayerError>;
