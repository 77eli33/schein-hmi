use axum::Router;
use axum::routing::get;
use tokio::net::TcpListener;

use crate::endpoints;

const SERVER_IP: &str = "127.0.0.1";
const SERVER_PORT: u16 = 8081;

pub async fn server_setup() -> (TcpListener, Router) {
    let app = Router::new()
        .route(endpoints::HEALTH_ENDPOINT_PATH, get(endpoints::health_endpoint));

    let address = format!("{}:{}", SERVER_IP, SERVER_PORT);

    let listener = TcpListener::bind(&address)
        .await
        .expect("Could not bind TCP Socket");

    println!("HTTP Server listening on {}", address);

    (listener, app)
}