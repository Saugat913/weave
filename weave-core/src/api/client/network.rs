use crate::api::{client::{base_api_client::BaseApiClient, error::ApiResult}, models::{common::ApiResponse, network::{CreateNetworkRequest, NetworkResponse}}};



pub struct NetworkApi<'a> {
    client: &'a BaseApiClient,
}

impl<'a> NetworkApi<'a> {
    pub fn new(client: &'a BaseApiClient) -> Self {
        Self { client }
    }

    pub async fn get_all(
        &self,
    ) -> ApiResult<ApiResponse<Vec<NetworkResponse>>> {
        self.client
            .request(reqwest::Method::GET, "/networks")
            .send()
            .await?
            .json()
            .await
    }

    pub async fn create(
        &self,
        body: CreateNetworkRequest,
    ) -> ApiResult<ApiResponse<NetworkResponse>> {
        self.client
            .request(reqwest::Method::POST, "/networks")
            .json(&body)
            .send()
            .await?
            .json()
            .await
    }

    pub async fn get(
        &self,
        id: &str,
    ) -> ApiResult<ApiResponse<NetworkResponse>> {
        self.client
            .request(reqwest::Method::GET, &format!("/networks/{id}"))
            .send()
            .await?
            .json()
            .await
    }

    pub async fn delete(&self, id: &str) -> ApiResult<()> {
        self.client
            .request(reqwest::Method::DELETE, &format!("/networks/{id}"))
            .send()
            .await?;
        Ok(())
    }

    pub async fn join(&self, id: &str) -> ApiResult<()> {
        self.client
            .request(reqwest::Method::POST, &format!("/networks/{id}/join"))
            .send()
            .await?;
        Ok(())
    }

    pub async fn leave(&self, id: &str) -> ApiResult<()> {
        self.client
            .request(reqwest::Method::POST, &format!("/networks/{id}/leave"))
            .send()
            .await?;
        Ok(())
    }
}