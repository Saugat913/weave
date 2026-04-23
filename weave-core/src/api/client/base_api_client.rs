use reqwest::{Client as HttpClient, RequestBuilder};
use std::sync::Arc;

#[derive(Clone)]
pub struct BaseApiClient {
    pub base_url: String,
    pub client: HttpClient,
    pub token: Arc<Option<String>>,
}

impl BaseApiClient {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into(),
            client: HttpClient::new(),
            token: Arc::new(None),
        }
    }

    pub fn with_token(mut self, token: String) -> Self {
        self.token = Arc::new(Some(token));
        self
    }

    pub fn request(&self, method: reqwest::Method, path: &str) -> RequestBuilder {
        let url = format!("{}{}", self.base_url, path);
        let mut req = self.client.request(method, url);

        if let Some(token) = self.token.as_ref() {
            req = req.bearer_auth(token);
        }

        req
    }
}