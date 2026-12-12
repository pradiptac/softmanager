use thiserror::Error;

#[derive(Debug, Error)]
pub enum SdkError {
    #[error("http error: {0}")]
    Http(#[from] reqwest::Error),
    #[error("api error {status}: {body}")]
    Api { status: u16, body: String },
    #[error("lease error: {0}")]
    Lease(#[from] licensing_core::LeaseError),
    #[error("storage error: {0}")]
    Storage(String),
    #[error("configuration: {0}")]
    Config(String),
    #[error("offline lease unavailable")]
    OfflineUnavailable,
    #[error("retries exhausted")]
    RetriesExhausted,
}
