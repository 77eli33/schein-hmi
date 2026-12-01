use serde::Deserialize;
use axum::Json;
use axum::http::StatusCode;

pub const DOOR_CLOSED_ENDPOINT: &str = "/door/is_closed";
pub const HEALTH_ENDPOINT: &str = "/health";
pub const DOOR_OPENED_ENDPOINT: &str = "/door/is_opened";

#[derive(Deserialize)]
pub struct SensorValue {
    pub value: bool,
}

pub async fn health_endpoint_handler() -> &'static str{
    "HMI Server healthy"
}

pub async fn door_is_closed_endpoint_handler(
    Json(data): Json<SensorValue>
) -> StatusCode {
    println!("Door closed: {}", data.value);

    StatusCode::NO_CONTENT
}

pub async fn door_is_opened_endpoint_handler(
    Json(data): Json<SensorValue>
) -> StatusCode {
    println!("Door opened: {}", data.value);

    StatusCode::NO_CONTENT
}