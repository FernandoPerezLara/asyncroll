# Scroll - Infinite Image Scrolling Application

A Rust-based application that provides infinite scrolling of images through a desktop interface, backed by a REST API and PostgreSQL database.

## Architecture

The project consists of two main components:

- **Interface** (`interface/`): REST API server built with Axum that manages image storage and retrieval
- **Application** (`application/`): Desktop application built with Dioxus that provides infinite scrolling image viewing

```
┌─────────────────┐    HTTP     ┌─────────────────┐    SQL     ┌─────────────────┐
│                 │   Requests  │                 │  Queries   │                 │
│ Desktop App     │ ──────────► │ REST API        │ ─────────► │ PostgreSQL      │
│ (Dioxus)        │             │ (Axum)          │            │ Database        │
│                 │ ◄────────── │                 │ ◄───────── │                 │
└─────────────────┘   Images    └─────────────────┘   Data     └─────────────────┘
```

## Database Schema

The application uses a PostgreSQL database with the following schema:

```sql
CREATE TABLE IF NOT EXISTS images (
    id SERIAL PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    type VARCHAR(100) NOT NULL,
    data BYTEA NOT NULL,
    date TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);
```

## Setup Instructions

### 1. Start the Database

Navigate to the `interface/` directory and start PostgreSQL using Docker Compose:

```bash
cd interface
docker compose up -d
```

This will:
- Start a PostgreSQL 17.5 container
- Create the database with the required schema
- Expose the database on port 5432

### 2. Start the REST API Server

From the `interface/` directory, start the API server with the required environment variables:

```bash
RUST_LOG=debug \
DATABASE_URL=postgresql://postgres:postgres@localhost:5432/postgres \
SERVER_HOST=localhost \
SERVER_PORT=3000 \
cargo run
```

The API server provides the following endpoints:
- `GET /image` - List all images (metadata only)
- `GET /image/{id}` - Get a specific image by ID
- `POST /image` - Upload a new image

### 3. Upload Images

Place your image files in the `interface/data/images/` directory, then run the upload script:

```bash
./upload_images.sh
```

The script will:
- Process all supported image formats (JPG, PNG, GIF, BMP, WebP)
- Convert images to base64 encoding
- Upload them to the API server
- Provide progress feedback and error handling

### 4. Start the Desktop Application

Navigate to the `application/` directory and start the desktop app:

```bash
cd ../application
dx run
```

This will launch the Dioxus desktop application with infinite scrolling capabilities.

## Configuration

### Environment Variables

The API server requires the following environment variables:

| Variable | Description | Example |
|----------|-------------|---------|
| `RUST_LOG` | Logging level | `debug` |
| `DATABASE_URL` | PostgreSQL connection string | `postgresql://postgres:postgres@localhost:5432/postgres` |
| `SERVER_HOST` | Server host address | `localhost` |
| `SERVER_PORT` | Server port number | `3000` |

### Application Configuration

The desktop application is configured via `application/Dioxus.toml` and includes:
- Window title: "Image infinite scrolling"
- Custom protocol handler for image loading
- Asset bundling for CSS styles

## Features

### REST API Features
- **Image Storage**: Store images as binary data in PostgreSQL
- **Metadata Management**: Track image names, types, and upload dates
- **Base64 Encoding**: Accept images in base64 format for easy uploading
- **CORS Support**: Handle cross-origin requests
- **Error Handling**: Comprehensive error responses and logging

### Desktop Application Features
- **Infinite Scrolling**: Load images progressively as you scroll
- **Auto-refresh**: Automatically check for new images every 5 seconds
- **Custom Protocol**: Efficient image loading through custom protocol handler
- **Responsive UI**: Smooth scrolling and loading states
- **Image Caching**: Browser-style caching with cache control headers

## API Endpoints

### List Images
```
GET /image
Response: Array of image metadata (without binary data)
```

### Get Specific Image
```
GET /image/{id}
Response: Raw image data with appropriate Content-Type header
```

### Upload Image
```
POST /image
Content-Type: application/json

Body:
{
    "name": "image_name",
    "type": "image/jpeg",
    "data": "base64_encoded_image_data"
}
```

## Development

### Running Tests

```bash
# Test the application logic
cd application
cargo test

# Test the API server
cd interface
cargo test
```

## Troubleshooting

### Database Connection Issues
- Ensure Docker is running and PostgreSQL container is started
- Check that port 5432 is not blocked by other services
- Verify the `DATABASE_URL` environment variable is correct

### API Server Issues
- Check that the server is running on the correct host and port
- Verify environment variables are set correctly
- Check logs for detailed error messages (`RUST_LOG=debug`)

### Image Upload Issues
- Ensure the API server is running before running the upload script
- Check that image files are in supported formats
- Verify `curl` and `base64` commands are available

### Desktop Application Issues
- Ensure the API server is running on `localhost:3000`
- Check that Dioxus CLI is installed (`cargo install dioxus-cli`)
- Verify the custom protocol handler is working correctly
