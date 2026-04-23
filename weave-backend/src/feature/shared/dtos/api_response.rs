use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;

#[derive(Serialize)]
pub struct ApiResponse<T> {
    pub message: String,
    pub data: Option<T>,

    #[serde(skip)]
    pub status_code: StatusCode,
}

impl<T> ApiResponse<T> {
    pub fn success(msg: &str, response: T) -> Self {
        Self {
            message: msg.to_string(),
            data: Some(response),
            status_code: StatusCode::OK,
        }
    }

    pub fn created(created_entity_name: &str, response: T) -> Self {
        Self {
            message: format!("Created {} Successfully!", created_entity_name),
            data: Some(response),
            status_code: StatusCode::CREATED,
        }
    }

    pub fn error(msg: &str, status_code: StatusCode) -> Self {
        Self {
            message: msg.to_string(),
            data: None,
            status_code: status_code,
        }
    }
}

impl<T> IntoResponse for ApiResponse<T>
where
    T: Serialize,
{
    fn into_response(self) -> Response {
        (self.status_code, Json(self)).into_response()
    }
}
