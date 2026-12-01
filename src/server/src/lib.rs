use std::path::PathBuf;

use axum::{Router, routing::get};
use tower_http::services::ServeDir;

pub fn app(static_dir: PathBuf) -> Router {
    Router::new()
        .route("/healthz", get(|| async { "ok" }))
        .fallback_service(
            ServeDir::new(static_dir)
                .precompressed_br()
                .precompressed_gzip(),
        )
}
