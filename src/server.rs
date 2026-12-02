use crate::tui::App;
use axum::Router;
use axum::routing::{get, post};
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::sync::Mutex;

use crate::endpoints;

const SERVER_IP: &str = "0.0.0.0";
const SERVER_PORT: u16 = 8081;

pub async fn server_setup(app_state: Arc<Mutex<App>>) -> (TcpListener, Router) {
    let app = Router::new()
        .route(
            endpoints::HEALTH_ENDPOINT,
            get(endpoints::health_endpoint_handler),
        )
        .route(
            endpoints::DOOR_CLOSED_ENDPOINT,
            post(endpoints::door_is_closed_endpoint_handler),
        )
        .route(
            endpoints::DOOR_OPENED_ENDPOINT,
            post(endpoints::door_is_opened_endpoint_handler),
        )
        .route(
            endpoints::MOTOR_IS_READY_ENDPOINT,
            post(endpoints::motor_is_ready_endpoint_handler),
        )
        .route(
            endpoints::MOTOR_HAS_ERROR_ENDPOINT,
            post(endpoints::motor_has_error_endpoint_handler),
        )
        .route(
            endpoints::MOTOR_IS_ON_ENDPOINT,
            post(endpoints::motor_is_on_endpoint_handler),
        )
        .with_state(app_state);

    let address = format!("{}:{}", SERVER_IP, SERVER_PORT);

    let listener = TcpListener::bind(&address)
        .await
        .expect("Could not bind TCP Socket");

    println!("HTTP Server listening on {}", address);

    (listener, app)
}
