use sqlx::prelude::FromRow;
use uuid::Uuid;

#[derive(Debug,FromRow)]
pub struct Network{
    pub id:Uuid,
    pub network_name:String,
    pub owner_id:Uuid
}