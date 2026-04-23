use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct ApiError {
    pub message: String,
    pub data: Option<()>,
}

pub type ApiResult<T> = Result<T, reqwest::Error>;