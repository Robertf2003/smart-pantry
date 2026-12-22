pub fn app() -> axum::Router {
    axum::Router::new().route("/health", axum::routing::get(health_endpoint))
}

async fn health_endpoint() -> impl axum::response::IntoResponse {
    let json_response = serde_json::json!({
        "status": "ok",
    });
    axum::Json(json_response)
}
