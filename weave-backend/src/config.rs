use crate::error::Result;
use serde::Deserialize;

fn default_port() -> u16 {
    return 8000;
}

#[derive(Debug, Deserialize)]
pub struct AppConfig {
    pub database_url: String,
    #[serde(default = "default_port")]
    pub server_port: u16,
    pub jwt_secret:String
}

impl AppConfig {
    pub fn from_env() -> Result<Self> {
        dotenvy::dotenv().ok();
        match envy::from_env::<AppConfig>() {
            Err(e) => Err(crate::error::AppError::Config(e.to_string())),
            Ok(config) => Ok(config),
        }
    }
}
