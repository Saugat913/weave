use crate::{
    error::{AppError, Result},
    feature::network::MemberRepository,
};
use uuid::Uuid;

use super::{NetworkRepository, entity::Network};

#[derive(Debug, Clone)]
pub struct NetworkService {
    network_repo: NetworkRepository,
    member_repo: MemberRepository,
}

impl NetworkService {
    pub fn new(network_repo: NetworkRepository, member_repo: MemberRepository) -> Self {
        Self {
            network_repo: network_repo,
            member_repo: member_repo,
        }
    }

    pub async fn create_network(&self, name: &str, owner_id: Uuid) -> Result<Network> {
        if name.is_empty() {
            return Err(AppError::Validation("network name required".into()));
        }
        let network = self.network_repo.create(name, owner_id).await?;
        Ok(network)
    }

    pub async fn get_network(&self, id: Uuid, user_id: Uuid) -> Result<Network> {
        if !(self.member_repo.is_member(user_id, id).await?) {
            return Err(AppError::Unauthorized);
        }
        let network = self
            .network_repo
            .find_by_id(id)
            .await
            .map_err(|_| AppError::NotFound)?;

        Ok(network)
    }

    pub async fn delete_network(&self, id: Uuid, user_id: Uuid) -> Result<()> {
        let network = self.get_network(id, user_id).await?;
        if network.owner_id != user_id {
            return Err(AppError::Unauthorized);
        }
        self.network_repo.delete(id).await?;
        Ok(())
    }

    pub async fn get_networks(&self, user_id: Uuid) -> Result<Vec<Network>> {
        let networks = self
            .member_repo
            .get_networks(user_id)
            .await
            .map_err(|e| AppError::Db(e))?;
        return Ok(networks);
    }

    pub async fn join_network(&self, network_id: Uuid, user_id: Uuid) -> Result<()> {
        self.member_repo.join(user_id, network_id).await?;
        return Ok(());
    }

    pub async fn leave_network(&self, network_id: Uuid, user_id: Uuid) -> Result<()> {
        self.member_repo.leave(user_id, network_id).await?;
        return Ok(());
    }
}
