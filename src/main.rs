mod client;
mod endpoints;
mod server;
mod tui;

use std::sync::Arc;
use tokio::sync::Mutex;

use crate::tui::App;

#[tokio::main]
async fn main() {
    let app = Arc::new(Mutex::new(tui::App::new()));
    /*
    let (listener, app) = server::server_setup(Arc::clone(&app)).await;

    let client = client::client_setup();

    client::open_door(&client).await;

    axum::serve(listener, app).await.unwrap();
    */

    tui::run(Arc::clone(&app)).await.unwrap();
}
