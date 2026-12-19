use axum::{Json, http::StatusCode, response::IntoResponse};

pub struct AppError {
    code: StatusCode,
    message: String
}

impl AppError {
    pub fn new(code: StatusCode, message: String) -> Self {
        Self {
            code,
            message
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        (
            self.code,
            Json(self.message)
        ).into_response()
    }
}
