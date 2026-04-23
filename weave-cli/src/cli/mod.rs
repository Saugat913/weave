mod auth_handler;
mod commands;
mod daemon_handler;
mod network_handler;
pub use commands::Cli;

pub(self) use commands::{CreateNetworkArgs, JoinLeaveNetworkArgs, LoginArgs, RegisterArgs};


use crate::auth_token;
use weave_core::api::BaseApiClient;

pub(self) fn create_base_client() -> BaseApiClient {
    let token = auth_token::get_token();
    BaseApiClient::new("http://localhost:8000").with_token(token.unwrap_or_default())
}
