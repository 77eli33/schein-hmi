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

    //let (listener, app) = server::server_setup(Arc::clone(&app)).await;

    let http_client = client::client_setup();

    let result = client::open_door(&http_client).await;

    println!("{:?}", result);

    //axum::serve(listener, app).await.unwrap();

    //tui::run(Arc::clone(&app)).await.unwrap();
}
