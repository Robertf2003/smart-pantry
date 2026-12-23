use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use smart_pantry_service::http::{AppState, app};
use tower::ServiceExt;

#[tokio::test]
async fn health_check_returns_200_and_ok() {
    dotenv::dotenv().ok();

    let database_username = std::env::var("PSQL_USER").expect("PSQL_USER must be set");
    let database_password = std::env::var("PSQL_PASSWORD").expect("PSQL_PASSWORD must be set");
    let database_url =
        format!("postgres://{database_username}:{database_password}@localhost/smart_pantry");

    let app_state = AppState {
        db: sqlx::postgres::PgPoolOptions::new()
            .max_connections(5)
            .connect(&database_url)
            .await
            .expect("Failed to create pool."),
    };

    let app = app(app_state);

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = response.into_body().collect().await.unwrap().to_bytes();
    let json: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json, json!({ "status": "ok" }));
}
