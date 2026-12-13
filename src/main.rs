use crud_for_devices::{crud::*, *};

#[tokio::main]
async fn main() {
    let state: Db = Arc::new(Mutex::new(Vec::new()));

    let devices_router = Router::new()
        .route("/", get(get_devices))
        .route("/create", post(create_device))
        .route("/update/{id}", patch(update_device))
        .route("/delete/{id}", delete(delete_device))
        .with_state(state);

    let app = Router::new().nest("/devices", devices_router);

    let listener = tokio::net::TcpListener::bind(format!("{IP}:{PORT}"))
        .await
        .unwrap_or_else(|error| panic!("Error: couldn't open port '{PORT}' on '{IP}': {error}"));

    axum::serve(listener, app).await.unwrap();
}
