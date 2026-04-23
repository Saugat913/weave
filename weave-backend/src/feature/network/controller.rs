use axum::{
    Json, Router,
    extract::{Path, State},
    routing::{ get, post},
};
use uuid::Uuid;

use crate::{
    error::Result,
    feature::{ApiResponse, AuthUser},
    state::AppState,
};

use super::{CreateNetworkRequest, NetworkResponse};

async fn create_network(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(payload): Json<CreateNetworkRequest>,
) -> Result<ApiResponse<NetworkResponse>> {
    let network = state
        .network_service
        .create_network(&payload.name, auth.user_id)
        .await?;

    Ok(ApiResponse::created("network", network.into()))
}

async fn get_all_network(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<ApiResponse<Vec<NetworkResponse>>> {
    let network = state.network_service.get_networks(user.user_id).await?;
    Ok(ApiResponse::success(
        "Network fetched",
        network.into_iter().map(Into::into).collect(),
    ))
}

async fn get_network(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<NetworkResponse>> {
    let network = state.network_service.get_network(id, user.user_id).await?;
    Ok(ApiResponse::success("Network fetched", network.into()))
}

async fn delete_network(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<()>> {
    state
        .network_service
        .delete_network(id, user.user_id)
        .await?;

    Ok(ApiResponse::success("Deleted successfully", ()))
}

async fn join_network(
    State(state): State<AppState>,
    user:AuthUser,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<()>> {
    state.network_service.join_network(id, user.user_id).await?;
    Ok(ApiResponse::success("Deleted successfully", ()))
}

async fn leave_network(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<()>> {
    state.network_service.leave_network(id, user.user_id).await?;
    Ok(ApiResponse::success("Deleted successfully", ()))
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", post(create_network).get(get_all_network))
        .route("/{id}", get(get_network).delete(delete_network))
        .route("/{id}/join", post(join_network))
        .route("/{id}/leave", post(leave_network))
}
