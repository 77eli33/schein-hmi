use axum::http::response;
use reqwest::Client;

const CONTROL_IP: &str = "127.0.0.1";
const CONTROL_PORT: u16 = 8080;

const DOOR_OPEN_PATH: &str = "/door/open";
const DOOR_CLOSE_PATH: &str = "/door/close";

pub fn client_setup() -> Client {
    Client::new()
}

pub async fn open_door(client: &Client){
    let url = format!(
        "http://{}:{}{}",
        CONTROL_IP,
        CONTROL_PORT,
        DOOR_OPEN_PATH
    );

    let response = client.post(&url)
        .send()
        .await;

    match response {
        Ok(response) => println!("HTTP {}", response.status()),
        Err(error) =>println!("Request failed: {}", error),
    }
}