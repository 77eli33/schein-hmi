mod client;
mod endpoints;
mod mock_controller;
mod server;
mod tui;

use std::sync::Arc;
use tokio::sync::Mutex;

use crate::tui::App;

const ENABLE_MOCK_CONTROLLER: bool = true;

#[tokio::main]
async fn main() {
    let app = Arc::new(Mutex::new(tui::App::new()));
    /*
    let (listener, app) = server::server_setup(Arc::clone(&app)).await;

    if ENABLE_MOCK_CONTROLLER {
        let (mock_listener, mock_app) = mock_controller::server_setup().await;
        tokio::spawn(async move {
            axum::serve(mock_listener, mock_app)
                .await
                .expect("Mock controller server failed");
        });
    }

    let client = client::client_setup();

    client::open_door(&client).await;

    axum::serve(listener, app).await.unwrap();
    */

    tui::run(Arc::clone(&app)).await.unwrap();
}
