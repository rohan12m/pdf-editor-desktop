use axum::{routing::get, Router};
use std::net::SocketAddr;
use tower_http::cors::CorsLayer;

#[tokio::main]
async fn main() {
    let cors = CorsLayer::very_permissive();
    let app = Router::new()
        .route("/health", get(|| async { "ok" }))
        .layer(cors);
    let addr = SocketAddr::from(([0,0,0,0], 12001));
    println!("Server listening on {}", addr);
    axum::Server::bind(&addr).serve(app.into_make_service()).await.unwrap();
}
