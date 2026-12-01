mod endpoints;
mod server;

#[tokio::main]
async fn main() {

    let (listener, app) = server::server_setup().await;

    axum::serve(listener, app).await.unwrap();
}
