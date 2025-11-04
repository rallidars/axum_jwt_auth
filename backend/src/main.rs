mod app;

pub const BACKEND_URL: &str = "0.0.0.0:3000";

#[tokio::main]
async fn main() {
    let app = app::app().await;
    let listener = tokio::net::TcpListener::bind(BACKEND_URL).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
