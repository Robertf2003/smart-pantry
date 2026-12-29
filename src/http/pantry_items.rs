pub fn router() -> axum::Router<AppState> {
    axum::Router::new().route("/api/pantry-items", get(list_items).post(add_item))
}

async fn list_items() -> impl axum::response::IntoResponse {
    let json_response = serde_json::json!({
        "status": "ok",
    });
    axum::Json(json_response)
}

async fn add_item() -> impl axum::response::IntoResponse {
    let json_response = serde_json::json!({
        "status": "ok",
    });
    axum::Json(json_response)
}
