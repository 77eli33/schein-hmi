pub const HEALTH_ENDPOINT_PATH: &str = "/health";

pub async fn health_endpoint() -> &'static str{
    "HMI Server healthy"
}