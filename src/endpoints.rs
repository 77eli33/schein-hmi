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
pub const MOTOR_IS_READY_ENDPOINT: &str = "/motor/is_ready";
pub const MOTOR_IS_ON_ENDPOINT: &str = "/motor/is_on";
pub const MOTOR_HAS_ERROR_ENDPOINT: &str = "/motor/has_error";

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

    StatusCode::NO_CONTENT
}

pub async fn door_is_opened_endpoint_handler(
    State(app): State<Arc<Mutex<App>>>,
    Json(data): Json<SensorValue>,
) -> StatusCode {
    let mut app = app.lock().await;
    app.set_opened(data.value);

    StatusCode::NO_CONTENT
}

pub async fn motor_is_ready_endpoint_handler(
    State(app): State<Arc<Mutex<App>>>,
    Json(data): Json<SensorValue>,
) -> StatusCode {
    let mut app = app.lock().await;
    app.set_motor_ready(data.value);

    StatusCode::NO_CONTENT
}

pub async fn motor_is_on_endpoint_handler(
    State(app): State<Arc<Mutex<App>>>,
    Json(data): Json<SensorValue>,
) -> StatusCode {
    let mut app = app.lock().await;
    app.set_motor_on(data.value);

    StatusCode::NO_CONTENT
}

pub async fn motor_has_error_endpoint_handler(
    State(app): State<Arc<Mutex<App>>>,
    Json(data): Json<SensorValue>,
) -> StatusCode {
    let mut app = app.lock().await;
    app.set_motor_error(data.value);

    StatusCode::NO_CONTENT
}
