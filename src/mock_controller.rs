use std::{sync::Arc, time::Duration};

use axum::{
    Json, Router,
    extract::{OriginalUri, State},
    http::StatusCode,
    response::IntoResponse,
    routing::post,
};
use reqwest::Client;
use serde::Serialize;
use tokio::{net::TcpListener, sync::Mutex, time::sleep};

const CONTROLLER_ADDRESS: &str = "127.0.0.1:8080";
const HMI_ADDRESS: &str = "http://127.0.0.1:8081";

const DOOR_OPEN_PATH: &str = "/door/open";
const DOOR_CLOSE_PATH: &str = "/door/close";
const SIMULATION_RESET_PATH: &str = "/simulation/reset";
const DOOR_IS_OPENED_PATH: &str = "/door/is_opened";
const DOOR_IS_CLOSED_PATH: &str = "/door/is_closed";

const MOVEMENT_DURATION: Duration = Duration::from_secs(2);

#[derive(Clone)]
struct ControllerState {
    client: Client,
    movement: Arc<Mutex<()>>,
}

#[derive(Serialize)]
struct SensorValue {
    value: bool,
}

pub async fn server_setup() -> (TcpListener, Router) {
    let state = ControllerState {
        client: Client::new(),
        movement: Arc::new(Mutex::new(())),
    };

    let app = Router::new()
        .route(DOOR_OPEN_PATH, post(command_handler))
        .route(DOOR_CLOSE_PATH, post(command_handler))
        .route(SIMULATION_RESET_PATH, post(command_handler))
        .with_state(state);

    let listener = TcpListener::bind(CONTROLLER_ADDRESS)
        .await
        .expect("Could not bind mock controller TCP socket");

    println!("Mock controller listening on {CONTROLLER_ADDRESS}");

    (listener, app)
}

async fn command_handler(
    State(state): State<ControllerState>,
    OriginalUri(uri): OriginalUri,
) -> StatusCode {
    println!("Mock controller: POST {}", uri.path());

    // Reset returns the simulated door to the closed position.
    let target_open = uri.path() == DOOR_OPEN_PATH;

    tokio::spawn(async move {
        // Queue movements in the background so acknowledgements stay immediate.
        let _movement = state.movement.lock().await;

        send_feedback(&state.client, DOOR_IS_OPENED_PATH, false).await;
        send_feedback(&state.client, DOOR_IS_CLOSED_PATH, false).await;

        sleep(MOVEMENT_DURATION).await;

        let target_path = if target_open {
            DOOR_IS_OPENED_PATH
        } else {
            DOOR_IS_CLOSED_PATH
        };
        send_feedback(&state.client, target_path, true).await;
    });

    StatusCode::ACCEPTED
}

async fn send_feedback(client: &Client, path: &str, value: bool) {
    let url = format!("{HMI_ADDRESS}{path}");

    // Use Axum's Serde serialization; Reqwest's JSON feature is not enabled.
    let body = Json(SensorValue { value }).into_response().into_body();
    let body = axum::body::to_bytes(body, usize::MAX)
        .await
        .expect("Could not read mock sensor JSON body");
    let response = client
        .post(&url)
        .header(reqwest::header::CONTENT_TYPE, "application/json")
        .body(body)
        .send()
        .await
        .and_then(reqwest::Response::error_for_status);

    match response {
        Ok(response) => println!(
            "Mock feedback: POST {url} {{\"value\": {value}}} -> {}",
            response.status()
        ),
        Err(error) => eprintln!("Mock feedback: POST {url} {{\"value\": {value}}} failed: {error}"),
    }
}
