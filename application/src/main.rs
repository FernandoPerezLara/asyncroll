use components::ImageScroll;
use dioxus::desktop::{Config, WindowBuilder};
use dioxus::prelude::*;
use http::Response;
use loader::Images;
use reqwest::Client;

mod components;
mod loader;

static MAIN_STYLE: Asset = asset!("/assets/main.css");

fn main() {
    let config = Config::new()
        .with_window(WindowBuilder::new().with_title("Image infinite scrolling"))
        .with_asynchronous_custom_protocol("myprotocol", |request, responder| {
            let raw_url = request.uri().to_string();

            tokio::spawn(async move {
                let path = raw_url.replace("myprotocol://", "");
                let url = format!("http://{path}");

                match Client::new().get(&url).send().await {
                    Ok(response) => {
                        let content_type = response
                            .headers()
                            .get("content-type")
                            .and_then(|value| value.to_str().ok())
                            .unwrap_or("image/jpeg")
                            .to_string();

                        match response.bytes().await {
                            Ok(bytes) => {
                                responder.respond(
                                    Response::builder()
                                        .status(200)
                                        .header("Content-Type", content_type)
                                        .header("Content-Length", bytes.len().to_string())
                                        .body(bytes.to_vec())
                                        .unwrap(),
                                );
                            },
                            Err(e) => {
                                eprintln!("Failed reading image: {e}");

                                responder.respond(
                                    Response::builder()
                                        .status(500)
                                        .header("Content-Type", "text/plain")
                                        .header("Content-Length", "20")
                                        .body("Internal Server Error".as_bytes().to_vec())
                                        .unwrap(),
                                );
                            },
                        }
                    },
                    Err(e) => {
                        eprintln!("Failed to fetch image: {e}");

                        responder.respond(
                            Response::builder()
                                .status(404)
                                .header("Content-Type", "text/plain")
                                .header("Content-Length", "20")
                                .body("Not found".as_bytes().to_vec())
                                .unwrap(),
                        );
                    },
                }
            });
        });

    dioxus::LaunchBuilder::new().with_cfg(config).launch(App);
}

#[component]
fn App() -> Element {
    let mut images_state = use_signal(|| None::<Images>);
    let mut is_loading = use_signal(|| false);
    let mut initial_load = use_signal(|| false);

    use_effect(move || {
        if !*initial_load.read() {
            spawn(async move {
                *is_loading.write() = true;

                let mut images = Images::new("http://localhost:3000/image");

                match images.fetch().await {
                    Ok(_) => {
                        *images_state.write() = Some(images);
                    },
                    Err(e) => {
                        eprintln!("Error fetching images: {e}");
                    },
                }

                *is_loading.write() = false;
                *initial_load.write() = true;
            });
        }
    });

    let load_images = move || async move {
        if *is_loading.read() {
            return;
        }

        *is_loading.write() = true;

        let current_images = images_state.read().clone();

        if let Some(mut images) = current_images {
            if !images.has_more_images() {
                *is_loading.write() = false;
                return;
            }

            images.get_next_images(10);

            *images_state.write() = Some(images);
        }

        *is_loading.write() = false;
    };

    rsx! {
        document::Link { rel: "stylesheet", href: MAIN_STYLE },

        match &*images_state.read() {
            Some(images) => {
                rsx! {
                    ImageScroll {
                        images: images.images.clone(),
                        on_load: move |_| {
                            spawn(load_images());
                        },
                        is_loading: *is_loading.read(),
                        has_more_images: images.has_more_images(),
                    }
                }
            },
            None => rsx! {
                div {
                    if *is_loading.read() {
                        "Loading..."
                    } else {
                        "Error loading images"
                    }
                }
            }
        }
    }
}
