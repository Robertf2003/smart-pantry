use axum::{Json, Router, routing::get};
use serde_json::json;

use super::AppState;

pub fn router() -> Router<AppState> {
    Router::new().route("/api/barcodes", get(list_items).post(add_item))
}

async fn list_items() -> impl axum::response::IntoResponse {
    let json_response = json!({
        "status": "ok",
    });
    Json(json_response)
}

async fn add_item() -> impl axum::response::IntoResponse {
    let json_response = json!({
        "status": "ok",
    });
    Json(json_response)
}
