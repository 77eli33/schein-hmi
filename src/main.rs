mod client;
mod endpoints;
mod server;
mod tui;

use std::sync::Arc;
use tokio::sync::Mutex;

use crate::tui::App;

#[tokio::main]
async fn main() {
    let http_client = client::client_setup();

    // Create App object
    let mut app = tui::App::new();

    // Initialize App Object with Sesnor Value via GET
    app.initialize(&http_client).await;

    // Make App object mutually exclusive (Mutex) and Allow shared Ownership (Arc)
    let app = Arc::new(Mutex::new(app));

    let (listener, router) = server::server_setup(Arc::clone(&app)).await;

    tokio::spawn(async move {
        axum::serve(listener, router).await.unwrap();
    });

    tui::run(Arc::clone(&app), http_client).await.unwrap();
}
