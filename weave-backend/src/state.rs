use crate::feature::{auth::AuthService, network::NetworkService, user::UserService};

#[derive(Debug,Clone)]
pub struct AppState {
    pub user_service:UserService,
    pub auth_service:AuthService,
    pub network_service:NetworkService,

    pub jwt_secret:String
}
