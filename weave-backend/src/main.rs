mod config;
mod error;
mod feature;
mod state;

use axum::{Router, routing::get};
use sqlx::PgPool;
use tokio::net::TcpListener;

use crate::{
    config::AppConfig,
    feature::{
        auth::{self, AuthService},
        network::{self, MemberRepository, NetworkRepository, NetworkService},
        user::{UserRepository, UserService},
    },
    state::AppState,
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = AppConfig::from_env()?;
    let db_pool = PgPool::connect(&config.database_url).await?;

    let user_repo = UserRepository::new(db_pool.clone());
    let user_service = UserService::new(user_repo.clone());
    let auth_service = AuthService::new(user_repo);
    let network_repo = NetworkRepository::new(db_pool.clone());
    let member_repo = MemberRepository::new(db_pool.clone());
    let network_service = NetworkService::new(network_repo, member_repo);

    let app_state = AppState {
        user_service: user_service,
        auth_service: auth_service,
        network_service: network_service,
        jwt_secret: config.jwt_secret,
    };

    let server_addresss = format!("0.0.0.0:{}", config.server_port);
    let listener = TcpListener::bind(&server_addresss).await?;
    let router = Router::new()
        .route("/health", get(async || "OK"))
        .nest("/auth", auth::routes())
        .nest("/networks", network::routes())
        .with_state(app_state);
    println!("Server running at http://{}", &server_addresss);
    axum::serve(listener, router).await?;

    Ok(())
}
