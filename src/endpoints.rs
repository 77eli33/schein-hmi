use crate::tui::App;
use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use serde::Deserialize;
use std::sync::Arc;
use tokio::sync::Mutex;

pub const DOOR_CLOSED_ENDPOINT: &str = "/door/is_closed";
pub const HEALTH_ENDPOINT: &str = "/health";
pub const DOOR_OPENED_ENDPOINT: &str = "/door/is_opened";

#[derive(Deserialize)]
pub struct SensorValue {
    pub value: bool,
}

pub async fn health_endpoint_handler() -> &'static str {
    "HMI Server healthy"
}

pub async fn door_is_closed_endpoint_handler(
    State(app): State<Arc<Mutex<App>>>,
    Json(data): Json<SensorValue>,
) -> StatusCode {
    let mut app = app.lock().await;
    app.set_closed(data.value);
    println!("Door closed: {}", data.value);

    StatusCode::NO_CONTENT
}

pub async fn door_is_opened_endpoint_handler(
    State(app): State<Arc<Mutex<App>>>,
    Json(data): Json<SensorValue>,
) -> StatusCode {
    let mut app = app.lock().await;
    app.set_opened(data.value);
    println!("Door opened: {}", data.value);

    StatusCode::NO_CONTENT
}
