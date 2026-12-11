use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;
use thiserror::Error;

/// Represents errors that can occur while handling an application request.
#[derive(Error, Debug)]
pub enum AppError {
    /// Indicates that the requested conversation does not exist.
    #[error("Conversation not found")]
    NotFound,

    /// Indicates that the request contains invalid data.
    #[error("{0}")]
    BadRequest(String),

    /// Indicates an error from the AI provider.
    #[error("AI provider error")]
    Llm(String),

    /// Indicates an error in chat storage.
    #[error("Chat storage error: {0}")]
    Stroage(String),
}

/// Converts an application error into an HTTP response with a JSON error message.
impl IntoResponse for AppError {
    /// Chooses an HTTP status code and creates the corresponding JSON response.
    fn into_response(self) -> Response {
        let status = match &self {
            AppError::NotFound => StatusCode::NOT_FOUND,
            AppError::BadRequest(_) => StatusCode::BAD_REQUEST,
            AppError::Llm(_) => StatusCode::BAD_GATEWAY,
            AppError::Stroage(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };

        if status.is_server_error() {
            tracing::error!("{self}");
        }

        (
            status,
            Json(json!({
                "error": self.to_string()
            })),
        )
            .into_response()
    }
}

/// Converts an HTTP client error into an AI-provider application error.
impl From<reqwest::Error> for AppError {
    /// Wraps the request error's message in an `AppError::Llm` variant.
    fn from(error: reqwest::Error) -> Self {
        AppError::Llm(error.to_string())
    }
}
