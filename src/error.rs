use thiserror::Error;

#[derive(Error, Debug)]
#[non_exhaustive]
pub enum Error {
    #[error("http request failed: {}", .0)]
    HttpError(#[source] reqwest::Error),
    #[error("box error: {}", .0)]
    BoxError(#[source] Box<dyn std::error::Error + Send + Sync>),
    #[error("failed parse json {0} {1}")]
    Json(#[source] serde_json::Error, String),
    #[error("http status {status}: {body}")]
    HttpStatus {
        status: reqwest::StatusCode,
        body: String,
    },
}
