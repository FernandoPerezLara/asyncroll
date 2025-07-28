use axum::http::StatusCode;
use axum::routing::get;
use axum::{Router, serve};
use dotenv::dotenv;
use tokio::net::TcpListener;
use tracing_subscriber::{EnvFilter, fmt};

#[tokio::main]
async fn main() {
    setup_logging();

    let app = create_router();
    let listener = create_listener().await;

    match listener {
        Ok(listener) => {
            serve(listener, app).await.unwrap();
            tracing::info!("Server started at http://0.0.0.0:3000");
        },
        Err(err) => {
            tracing::error!("Failed to bind to port: {}", err);
        },
    }
}

fn setup_logging() {
    dotenv().ok();

    if let Ok(env_filter) = EnvFilter::try_from_default_env() {
        fmt().with_env_filter(env_filter).init();
    }
}

fn create_router() -> Router {
    Router::new().route("/image", get(list_images))
}

async fn create_listener() -> Result<TcpListener, std::io::Error> {
    TcpListener::bind("0.0.0.0:3000").await
}

async fn list_images() -> StatusCode {
    StatusCode::OK
}
