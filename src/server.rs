use axum::Router;
use axum::routing::{get, post};
use tokio::net::TcpListener;

use crate::endpoints;

const SERVER_IP: &str = "127.0.0.1";
const SERVER_PORT: u16 = 8081;

pub async fn server_setup() -> (TcpListener, Router) {
    let app = Router::new()
        .route(
            endpoints::HEALTH_ENDPOINT,
            get(endpoints::health_endpoint_handler)
        )
        .route(
            endpoints::DOOR_CLOSED_ENDPOINT,
            post(endpoints::door_is_closed_endpoint_handler)
        )
        .route(
            endpoints::DOOR_OPENED_ENDPOINT,
            post(endpoints::door_is_opened_endpoint_handler)
        );

    let address = format!("{}:{}", SERVER_IP, SERVER_PORT);

    let listener = TcpListener::bind(&address)
        .await
        .expect("Could not bind TCP Socket");

    println!("HTTP Server listening on {}", address);

    (listener, app)
}