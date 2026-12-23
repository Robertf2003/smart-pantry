use axum::{Json, Router, routing::get};
use serde_json::json;

use super::AppState;

pub fn router() -> Router<AppState> {
    Router::new().route("/api/health", get(health_check))
}

async fn health_check() -> impl axum::response::IntoResponse {
    let json_response = json!({
        "status": "ok",
    });
    Json(json_response)
}
