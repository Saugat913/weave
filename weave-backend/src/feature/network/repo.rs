use crate::feature::user::User;

use super::entity::Network;
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct NetworkRepository {
    pool: PgPool,
}

impl NetworkRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, name: &str, owner_id: Uuid) -> Result<Network, sqlx::Error> {
        let id = Uuid::now_v7();

        let network = sqlx::query_as!(
            Network,
            r#"
            INSERT INTO network (id, network_name, owner_id)
            VALUES ($1, $2, $3)
            RETURNING id, network_name, owner_id
            "#,
            id,
            name,
            owner_id
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(network)
    }

    pub async fn find_by_id(&self, id: Uuid) -> Result<Network, sqlx::Error> {
        let network = sqlx::query_as!(
            Network,
            r#"
            SELECT id, network_name, owner_id
            FROM network
            WHERE id = $1
            "#,
            id
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(network)
    }

    pub async fn delete(&self, id: Uuid) -> Result<(), sqlx::Error> {
        sqlx::query!("DELETE FROM network WHERE id = $1", id)
            .execute(&self.pool)
            .await?;

        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct MemberRepository {
    pool: PgPool,
}

impl MemberRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn join(&self, user_id: Uuid, network_id: Uuid) -> Result<(), sqlx::Error> {
        sqlx::query!(
            r#"
        INSERT INTO member (user_id,network_id)
        VALUES ($1, $2) 
        ON CONFLICT DO NOTHING
        "#,
            user_id,
            network_id
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn leave(&self, user_id: Uuid, network_id: Uuid) -> Result<(), sqlx::Error> {
        sqlx::query!(
            r#"
            DELETE FROM member 
            WHERE user_id = $1 and network_id = $2  
            "#,
            user_id,
            network_id
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn is_member(&self, user_id: Uuid, network_id: Uuid) -> Result<bool, sqlx::Error> {
        let exists = sqlx::query_scalar!(
            r#"
            SELECT EXISTS(
                SELECT 1 FROM member WHERE user_id=$1 and network_id=$2
            )
            "#,
            user_id,
            network_id
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(exists.unwrap_or(false))
    }

    pub async fn get_members(&self, network_id: Uuid) -> Result<Vec<User>, sqlx::Error> {
        let members = sqlx::query_as!(
            User,
            r#"
            SELECT u.id ,u.username,u.email,u.password_hash,u.created_at,u.updated_at
            FROM users u
            JOIN member m ON m.user_id = u.id
            WHERE m.network_id = $1
        "#,
            network_id
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(members)
    }

    pub async fn get_networks(&self, user_id: Uuid) -> Result<Vec<Network>, sqlx::Error> {
        let networks = sqlx::query_as!(
            Network,
            r#"
             SELECT n.id,n.network_name,n.owner_id 
             FROM network n
             JOIN member m on m.network_id = n.id 
             WHERE m.user_id = $1  
            "#,
            user_id
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(networks)
    }
}
