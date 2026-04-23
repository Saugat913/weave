use crate::{error::Result, feature::ApiResponse, state::AppState};

use axum::{Router, extract::State, routing::post};

use super::{LoginRequest, LoginResponse, RegisterRequest, RegisterResponse};

pub async fn register(
    State(state): State<AppState>,
    axum::Json(payload): axum::Json<RegisterRequest>,
) -> Result<ApiResponse<RegisterResponse>> {
    let user = state
        .auth_service
        .register(&payload.username, &payload.email, &payload.password)
        .await?;

    Ok(ApiResponse::created("user", user.into()))
}

pub async fn login(
    State(state): State<AppState>,
    axum::Json(payload): axum::Json<LoginRequest>,
) -> Result<ApiResponse<LoginResponse>> {
    let tokens = state
        .auth_service
        .login(&payload.email, &payload.password, &state.jwt_secret)
        .await?;

    let response = LoginResponse {
        access_token: tokens.access_token,
        refresh_token: tokens.refresh_token,
        token_type: "Bearer".into(),
    };

    Ok(ApiResponse::success("Login successful", response))
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
}
