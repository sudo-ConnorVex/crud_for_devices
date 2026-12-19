use sea_orm::{
    Database, DatabaseConnection
};
use std::env;

pub async fn init_db() -> DatabaseConnection {
    match Database::connect(
        env::var("DATABASE_URL").expect("Error: couldn't find 'DATABASE_URL'")
    ).await {
        Ok(db) => db,
        Err(e) => panic!("Error: failed to connect to database: '{e}'")
    }
}
