use crate::api::{client::{base_api_client::BaseApiClient, error::ApiResult}, models::{auth::{LoginRequest, LoginResponse, RegisterRequest, RegisterResponse}, common::ApiResponse}};


pub struct AuthApi<'a> {
    client: &'a BaseApiClient,
}

impl<'a> AuthApi<'a> {
    pub fn new(client: &'a BaseApiClient) -> Self {
        Self { client }
    }

    pub async fn register(
        &self,
        body: RegisterRequest,
    ) -> ApiResult<ApiResponse<RegisterResponse>> {
        self.client
            .request(reqwest::Method::POST, "/auth/register")
            .json(&body)
            .send()
            .await?
            .json()
            .await
    }

    pub async fn login(
        &self,
        body: LoginRequest,
    ) -> ApiResult<ApiResponse<LoginResponse>> {
        self.client
            .request(reqwest::Method::POST, "/auth/login")
            .json(&body)
            .send()
            .await?
            .json()
            .await
    }
}