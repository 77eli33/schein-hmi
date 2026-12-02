use axum::http::response;
use reqwest::Client;

const CONTROL_IP: &str = "127.0.0.1";
const CONTROL_PORT: u16 = 8080;

const DOOR_OPEN_PATH: &str = "/door/open";
const DOOR_CLOSE_PATH: &str = "/door/close";
const SIMULATION_RESET_PATH: &str = "/simulation/reset";

pub fn client_setup() -> Client {
    Client::new()
}

pub async fn open_door(client: &Client) {
    send_command(client, DOOR_OPEN_PATH).await;
}

pub async fn close_door(client: &Client) {
    send_command(client, DOOR_CLOSE_PATH).await;
}

pub async fn reset_simulation(client: &Client) {
    send_command(client, SIMULATION_RESET_PATH).await;
}

async fn send_command(client: &Client, path: &str) {
    let url = format!("http://{}:{}{}", CONTROL_IP, CONTROL_PORT, path);

    let response = client.post(&url).send().await;

    match response {
        Ok(response) => println!("HTTP {}", response.status()),
        Err(error) => println!("Request failed: {}", error),
    }
}
