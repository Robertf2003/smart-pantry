mod http;

#[tokio::main]
async fn main() {
    env_logger::init();
    log::info!("Smart-Pantry service initializing...");

    dotenv::dotenv().ok();

    // Sign into database to verify we can atleast sign into it
    let database_username = std::env::var("PSQL_USER").expect("PSQL_USER must be set");
    let database_password = std::env::var("PSQL_PASSWORD").expect("PSQL_PASSWORD must be set");
    let database_url =
        format!("postgres://{database_username}:{database_password}@localhost/smart_pantry");

    let app_state = http::AppState {
        db: sqlx::postgres::PgPoolOptions::new()
            .max_connections(5)
            .connect(&database_url)
            .await
            .expect("Failed to create pool."),
    };

    let app = http::app(app_state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
    log::info!("Server started successfully at 0.0.0.0:3000");
}
