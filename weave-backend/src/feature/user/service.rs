use super::entity::User;
use super::repo::UserRepository;
use crate::error::{AppError, Result};
use uuid::Uuid;


#[derive(Debug,Clone)]
pub struct UserService {
    repo: UserRepository,
}

impl UserService {
    pub fn new(repo: UserRepository) -> Self {
        Self { repo }
    }

    pub async fn create_user(
        &self,
        username: &str,
        email: &str,
        password_hash: &str,
    ) -> Result<User> {
        if username.is_empty() {
            return Err(AppError::Validation("username required".into()));
        }

        if !email.contains("@") {
            return Err(AppError::Validation("invalid email".into()));
        }

        if let Ok(_) = self.repo.find_by_email(email).await {
            return Err(AppError::Conflict("email already exists".into()));
        }

        let user = self
            .repo
            .create(username, email, password_hash)
            .await
            .map_err(AppError::Db)?;

        Ok(user)
    }

    pub async fn get_user(&self, id: Uuid) -> Result<User> {
        let user = self
            .repo
            .find_by_id(id)
            .await
            .map_err(|_| AppError::NotFound)?;

        Ok(user)
    }

    pub async fn delete_user(&self, id: Uuid) -> Result<()> {
        self.repo.delete(id).await.map_err(AppError::Db)?;
        Ok(())
    }
}
