mod barcodes;
mod health_check;

use tower_http::trace::TraceLayer;

#[derive(Clone)]
pub struct AppState {
    pub db: sqlx::postgres::PgPool,
}

pub fn app(state: AppState) -> axum::Router {
    axum::Router::new()
        .merge(health_check::router())
        .merge(barcodes::router())
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
