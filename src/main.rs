mod endpoints;
mod server;
mod client;

#[tokio::main]
async fn main() {

    let (listener, app) = server::server_setup().await;

    let client = client::client_setup();


    axum::serve(listener, app).await.unwrap();
}
