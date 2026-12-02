use reqwest::Client;
use serde::Deserialize;
use std::fmt;
use std::time::Duration;

const CONTROL_IP: &str = "0.0.0.0";
const CONTROL_PORT: u16 = 8080;

const DOOR_OPEN_PATH: &str = "/door/open";
const DOOR_CLOSE_PATH: &str = "/door/close";
const SIMULATION_RESET_PATH: &str = "/reset";

const DOOR_IS_OPENED_PATH: &str = "/door/is_opened";
const DOOR_IS_CLOSED_PATH: &str = "/door/is_closed";
const MOTOR_IS_READY_PATH: &str = "/motor/is_ready";
const MOTOR_IS_ON_PATH: &str = "/motor/is_on";
const MOTOR_HAS_ERROR_PATH: &str = "/motor/has_error";

#[derive(Deserialize)]
struct SensorValue {
    value: bool,
}

#[derive(Debug)]
pub enum CommandResult {
    Accepted,
    Rejected,
    UnexpectedStatus(u16),
    ConnectionError,
}

impl fmt::Display for CommandResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Accepted => f.write_str("Command accepted"),
            Self::Rejected => f.write_str("Command rejected"),
            Self::UnexpectedStatus(status) => write!(f, "Unexpected HTTP status: {status}"),
            Self::ConnectionError => f.write_str("Connection error"),
        }
    }
}

#[derive(Debug)]
pub enum SensorError {
    UnexpectedStatus(u16),
    ConnectionError(reqwest::Error),
    DeserializationError(reqwest::Error),
}

impl fmt::Display for SensorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnexpectedStatus(status) => write!(f, "Unexpected HTTP status: {status}"),
            Self::ConnectionError(error) => write!(f, "Connection error: {error}"),
            Self::DeserializationError(error) => write!(f, "Deserialization error: {error}"),
        }
    }
}

pub fn client_setup() -> Client {
    Client::builder()
        .timeout(Duration::from_secs(3))
        .build()
        .expect("Could not initialize HTTP client")
}

pub async fn open_door(client: &Client) -> CommandResult {
    send_command(client, DOOR_OPEN_PATH).await
}

pub async fn close_door(client: &Client) -> CommandResult {
    send_command(client, DOOR_CLOSE_PATH).await
}

pub async fn reset_simulation(client: &Client) -> CommandResult {
    send_command(client, SIMULATION_RESET_PATH).await
}

pub async fn get_door_is_opened(client: &Client) -> Result<bool, SensorError> {
    get_sensor_value(client, DOOR_IS_OPENED_PATH).await
}

pub async fn get_door_is_closed(client: &Client) -> Result<bool, SensorError> {
    get_sensor_value(client, DOOR_IS_CLOSED_PATH).await
}

pub async fn get_motor_is_ready(client: &Client) -> Result<bool, SensorError> {
    get_sensor_value(client, MOTOR_IS_READY_PATH).await
}

pub async fn get_motor_is_on(client: &Client) -> Result<bool, SensorError> {
    get_sensor_value(client, MOTOR_IS_ON_PATH).await
}

pub async fn get_motor_has_error(client: &Client) -> Result<bool, SensorError> {
    get_sensor_value(client, MOTOR_HAS_ERROR_PATH).await
}

async fn send_command(client: &Client, path: &str) -> CommandResult {
    let url = format!("http://{}:{}{}", CONTROL_IP, CONTROL_PORT, path);

    let response = client.post(&url).send().await;

    match response {
        Ok(response) => match response.status().as_u16() {
            202 => CommandResult::Accepted,
            409 => CommandResult::Rejected,
            status => CommandResult::UnexpectedStatus(status),
        },

        Err(_) => CommandResult::ConnectionError,
    }
}

async fn get_sensor_value(client: &Client, path: &str) -> Result<bool, SensorError> {
    let url = format!("http://{}:{}{}", CONTROL_IP, CONTROL_PORT, path);
    let response = client
        .get(&url)
        .send()
        .await
        .map_err(SensorError::ConnectionError)?;

    if !response.status().is_success() {
        return Err(SensorError::UnexpectedStatus(response.status().as_u16()));
    }

    let sensor = response
        .json::<SensorValue>()
        .await
        .map_err(SensorError::DeserializationError)?;

    Ok(sensor.value)
}
