use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
pub struct CreateNetworkRequest {
    pub name: String,
}

#[derive(Debug, Deserialize)]
pub struct NetworkResponse {
    pub id: String,
    pub name: String,
    pub owner_id: String,
}