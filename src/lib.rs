pub mod crud;

pub use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{delete, get, patch, post},
};
pub use serde::{Deserialize, Serialize};
pub use std::sync::{Arc, Mutex};

pub const IP: &str = "0.0.0.0";
pub const PORT: u16 = 8000;

#[derive(Debug, Deserialize, Clone, Serialize, PartialEq)]
pub enum Category {
    Phone,
    Laptop,
    Pc,
    Tablet,
    Other,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Devices {
    pub id: u64,
    pub name: String,
    pub model: String,
    pub category: Category,
    pub online: bool,
}

// CRUD
// C (create)
#[derive(Deserialize, Debug, Clone)]
pub struct CreateDevice {
    pub name: Option<String>,
    pub model: Option<String>,
    pub category: Option<Category>,
    pub online: Option<bool>,
}

// R (read)
#[derive(Deserialize, Debug, Clone)]
pub struct SearchDevices {
    pub id: Option<u64>,
    pub name: Option<String>,
    pub model: Option<String>,
    pub category: Option<Category>,
    pub online: Option<bool>,
}

// U (update)
#[derive(Deserialize, Debug, Clone)]
pub struct UpdateDevice {
    pub name: Option<String>,
    pub model: Option<String>,
    pub category: Option<Category>,
    pub online: Option<bool>,
}

#[derive(Serialize, Debug)]
pub struct Message {
    pub value: String,
}

pub type Db = Arc<Mutex<Vec<Devices>>>;
