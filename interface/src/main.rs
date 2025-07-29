use axum::extract::State;
use axum::http::StatusCode;
use axum::response::Json;
use axum::routing::get;
use axum::{Router, serve};
use dotenv::dotenv;
use serde::{Deserialize, Serialize};
use sqlx::postgres::PgPoolOptions;
use sqlx::{Pool, Postgres, Row};
use tokio::net::TcpListener;
use tracing_subscriber::{EnvFilter, fmt};

#[derive(Serialize, Deserialize)]
struct ImageInfo {
    id: i32,
    name: String,
    r#type: String,
    date: chrono::DateTime<chrono::Utc>,
}

#[tokio::main]
async fn main() {
    setup_logging();

    let pool = match create_pool().await {
        Ok(pool) => pool,
        Err(err) => {
            tracing::error!("Failed to create database pool: {}", err);
            return;
        },
    };

    tracing::debug!("Database pool created");

    let addr = "localhost:3000";

    let app = create_router(pool);
    let listener = match create_listener(addr).await {
        Ok(listener) => {
            tracing::info!("Server started at {}", &addr);
            listener
        },
        Err(err) => {
            tracing::error!("Failed to bind to port: {}", err);
            return;
        },
    };

    if let Err(err) = serve(listener, app).await {
        tracing::error!("Server error: {}", err);
    }
}

fn setup_logging() {
    dotenv().ok();

    if let Ok(env_filter) = EnvFilter::try_from_default_env() {
        fmt().with_env_filter(env_filter).init();
    }
}

async fn create_pool() -> Result<Pool<Postgres>, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(5)
        .connect("postgres://admin:admin@localhost:5432/mydb")
        .await
}

fn create_router(pool: Pool<Postgres>) -> Router {
    Router::new()
        .route("/image", get(list_images))
        .with_state(pool)
}

async fn create_listener(addr: &str) -> Result<TcpListener, std::io::Error> {
    TcpListener::bind(&addr).await
}

async fn list_images(
    State(pool): State<Pool<Postgres>>,
) -> Result<Json<Vec<ImageInfo>>, StatusCode> {
    match sqlx::query("SELECT id, name, type, date FROM images ORDER BY date DESC")
        .fetch_all(&pool)
        .await
    {
        Ok(rows) => {
            let images = rows
                .into_iter()
                .map(|row| ImageInfo {
                    id: row.get("id"),
                    name: row.get("name"),
                    r#type: row.get("type"),
                    date: row.get("date"),
                })
                .collect();

            Ok(Json(images))
        },
        Err(err) => {
            tracing::error!("Failed to fetch images: {}, returning demo data", err);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        },
    }
}
