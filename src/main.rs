#[tokio::main]
async fn main() {
    env_logger::init();
    log::info!("Smart-Pantry service initializing...");

    let app = smart_pantry_service::app();

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
    log::info!("Server started successfully at 0.0.0.0:3000");
}
