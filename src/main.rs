mod api;
mod db;
mod entities;
mod utils;

use api::devices_crud::{delete_device, get_devices, post_device, put_device};

use axum::{Router, routing::get};

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let app = Router::new()
        .route(
            "/devices",
            get(get_devices)
                .post(post_device)
                .put(put_device)
                .delete(delete_device),
        )
        .with_state(db::init_db().await);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8000")
        .await
        .expect("Error: failed to open server on ip 0.0.0.0 port 8000");
    println!("INFO: WebServer is open on 0.0.0.0:8000");

    axum::serve(listener, app)
        .await
        .expect("Error: failed to serve app")
}
