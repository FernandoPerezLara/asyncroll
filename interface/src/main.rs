use axum::extract::{Path, State};
use axum::http::{StatusCode, header};
use axum::response::{Json, Response};
use axum::routing::{get, post};
use axum::{Router, serve};
use dotenv::dotenv;
use serde::{Deserialize, Serialize};
use sqlx::postgres::PgPoolOptions;
use sqlx::{Pool, Postgres, Row};
use std::env;
use tokio::net::TcpListener;
use tracing_subscriber::{EnvFilter, fmt};
use base64::{Engine as _, engine::general_purpose};

#[derive(Serialize, Deserialize)]
struct ImageInfo {
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<i32>,
    name: String,
    r#type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    date: Option<chrono::DateTime<chrono::Utc>>,
    data: String, // Base64 encoded data
}

struct Config {
    database_url: String,
    server_host: String,
    server_port: u16,
}

impl Config {
    fn from_env() -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self {
            database_url: env::var("DATABASE_URL")?,
            server_host: env::var("SERVER_HOST")?,
            server_port: env::var("SERVER_PORT")?.parse()?,
        })
    }

    fn server_url(&self) -> String {
        format!("{}:{}", self.server_host, self.server_port)
    }
}

#[tokio::main]
async fn main() {
    setup_logging();

    let config = match Config::from_env() {
        Ok(config) => config,
        Err(err) => {
            tracing::error!("Failed to load configuration: {}", err);
            return;
        },
    };

    let pool = match create_pool(&config).await {
        Ok(pool) => {
            tracing::debug!("Database pool created");
            pool
        },
        Err(err) => {
            tracing::error!("Failed to create database pool: {}", err);
            return;
        },
    };

    let app = create_router(pool);

    let listener = match create_listener(&config).await {
        Ok(listener) => {
            tracing::info!("Server started at {}", &config.server_url());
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

async fn create_pool(config: &Config) -> Result<Pool<Postgres>, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(5)
        .connect(&config.database_url)
        .await
}

fn create_router(pool: Pool<Postgres>) -> Router {
    Router::new()
        .route("/image", get(list_images))
        .route("/image/{id}", get(get_image))
        .route("/image", post(post_image))
        .with_state(pool)
}

async fn create_listener(config: &Config) -> Result<TcpListener, std::io::Error> {
    TcpListener::bind(&config.server_url()).await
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
                    id: Some(row.get("id")),
                    name: row.get("name"),
                    r#type: row.get("type"),
                    date: Some(row.get("date")),
                    data: String::new(),
                })
                .collect();

            Ok(Json(images))
        },
        Err(err) => {
            tracing::error!("Failed to fetch images: {}", err);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        },
    }
}

async fn get_image(
    Path(id): Path<i32>,
    State(pool): State<Pool<Postgres>>,
) -> Result<Response, StatusCode> {
    match sqlx::query("SELECT type, data FROM images WHERE id = $1")
        .bind(&id)
        .fetch_one(&pool)
        .await
    {
        Ok(data) => {
            let image_type: String = data.get("type");
            let image_data: Vec<u8> = data.get("data");

            tracing::info!("Fetched image with id {}", id);

            let response = Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, image_type)
                .header(header::CACHE_CONTROL, "public, max-age=3600")
                .body(image_data.into())
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

            Ok(response)
        },
        Err(err) => {
            tracing::error!("Failed to fetch images: {}", err);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        },
    }
}

async fn post_image(
    State(pool): State<Pool<Postgres>>,
    Json(image): Json<ImageInfo>,
) -> Result<StatusCode, StatusCode> {
    let image_data = match general_purpose::STANDARD.decode(&image.data) {
        Ok(data) => data,
        Err(_) => {
            tracing::error!("Failed to decode Base64 data");
            return Err(StatusCode::BAD_REQUEST);
        }
    };

    match sqlx::query("INSERT INTO images (name, type, date, data) VALUES ($1, $2, $3, $4)")
        .bind(&image.name)
        .bind(&image.r#type)
        .bind(chrono::Utc::now())
        .bind(&image_data)
        .execute(&pool)
        .await
    {
        Ok(_) => {
            tracing::info!("Inserted image with name {}", image.name);

            Ok(StatusCode::CREATED)
        },
        Err(err) => {
            tracing::error!("Failed to insert image: {}", err);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        },
    }
}
