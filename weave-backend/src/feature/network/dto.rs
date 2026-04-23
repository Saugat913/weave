use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Deserialize)]
pub struct CreateNetworkRequest {
    pub name: String,
}

#[derive(Serialize)]
pub struct NetworkResponse {
    pub id: Uuid,
    pub name: String,
    pub owner_id: Uuid,
}

impl From<super::entity::Network> for NetworkResponse {
    fn from(n: super::entity::Network) -> Self {
        Self {
            id: n.id,
            name: n.network_name,
            owner_id: n.owner_id,
        }
    }
}