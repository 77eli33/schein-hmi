mod endpoints;

use axum::Router;
use axum::routing::get;
use tokio::net::TcpListener;

use crate::endpoints::HEALTH_ENDPOINT_PATH;

const SERVER_IP: &str = "127.0.0.1";
const SERVER_PORT: u16 = 8081;

#[tokio::main]
async fn main() {


    // --- Server Setup START
    
    let app = Router::new()
    .route(HEALTH_ENDPOINT_PATH, get(endpoints::health_endpoint));

    let address = format!("{}:{}", SERVER_IP, SERVER_PORT);

    let listener = TcpListener::bind(&address)
        .await
        .expect("Could not bind TCP Socket");

    println!("HTTP Server listening on port {}", address);

    // --- Server Setup DONE

    axum::serve(listener, app).await.unwrap();
}
