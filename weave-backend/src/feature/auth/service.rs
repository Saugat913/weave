use crate::error::{AppError, Result};
use crate::feature::user::User;
use crate::feature::user::UserRepository;

use super::entity::Token;
use super::entity::TokenClaims;

use anyhow::anyhow;
use argon2::password_hash::rand_core::OsRng;
use argon2::{
    Argon2,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
};
use chrono::{Duration, Utc};
use jsonwebtoken::{EncodingKey, Header, encode};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct AuthService {
    repo: UserRepository,
}



impl AuthService {
    pub fn new(repo: UserRepository) -> Self {
        Self { repo }
    }

    pub async fn register(&self, username: &str, email: &str, password: &str) -> Result<User> {
        if username.is_empty() {
            return Err(AppError::Validation("username required".into()));
        }

        if !email.contains("@") {
            return Err(AppError::Validation("invalid email".into()));
        }

        if self.repo.find_by_email(email).await.is_ok() {
            return Err(AppError::Conflict("email already exists".into()));
        }

        let salt = SaltString::generate(&mut OsRng);
        let argon2 = Argon2::default();

        let password_hash = argon2
            .hash_password(password.as_bytes(), &salt)
            .map_err(|e| AppError::Internal(anyhow!(e.to_string())))?
            .to_string();

        let user = self.repo.create(username, email, &password_hash).await?;

        Ok(user)
    }

    pub async fn login(&self, email: &str, password: &str, jwt_secret: &str) -> Result<Token> {
        let user = self
            .repo
            .find_by_email(email)
            .await
            .map_err(|_| AppError::Unauthorized)?;

        let parsed_hash =
            PasswordHash::new(&user.password_hash).map_err(|_| AppError::Unauthorized)?;

        let argon2 = Argon2::default();

        argon2
            .verify_password(password.as_bytes(), &parsed_hash)
            .map_err(|_| AppError::Unauthorized)?;

        let now = Utc::now();
        let iat = now.timestamp();
        let exp = (now + Duration::minutes(60)).timestamp();
        let claims =  TokenClaims{
            exp: exp,
            iat: iat,
            sub: user.id.to_string(),
        };

        let acess_token = encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(jwt_secret.as_bytes()),
        )
        .map_err(|e| AppError::Internal(anyhow!("Cannot Encode the jwt token")))?;

        let refresh_token = Uuid::now_v7().to_string();
        Ok(Token {
            access_token: acess_token,
            refresh_token: refresh_token,
            token_type: "Bearer".to_string(),
        })
    }
}
