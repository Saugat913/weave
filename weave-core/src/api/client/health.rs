use crate::api::client::{base_api_client::BaseApiClient, error::ApiResult};


pub struct HealthApi<'a> {
    client: &'a BaseApiClient,
}

impl<'a> HealthApi<'a> {
    pub fn new(client: &'a BaseApiClient) -> Self {
        Self { client }
    }

    pub async fn check(&self) -> ApiResult<String> {
        self.client
            .request(reqwest::Method::GET, "/health")
            .send()
            .await?
            .json()
            .await
    }
}