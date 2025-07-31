use components::ImageScroll;
use dioxus::desktop::{Config, WindowBuilder};
use dioxus::prelude::*;
use http::Response;
use loader::Images;
use reqwest::Client;
use tokio::time::Duration;
use tokio::time::sleep;

mod components;
mod loader;

static MAIN_STYLE: Asset = asset!("/assets/main.css");

fn main() {
    let config = Config::new()
        .with_window(WindowBuilder::new().with_title("Image infinite scrolling"))
        .with_asynchronous_custom_protocol("myprotocol", |request, responder| {
            tokio::spawn(async move {
                let url = request
                    .uri()
                    .to_string()
                    .replace("myprotocol://", "http://");

                let response = match Client::new().get(&url).send().await {
                    Ok(res) => {
                        let content_type = res
                            .headers()
                            .get("content-type")
                            .and_then(|v| v.to_str().ok())
                            .unwrap_or("image/jpeg")
                            .to_string();

                        match res.bytes().await {
                            Ok(bytes) => Response::builder()
                                .status(200)
                                .header("Content-Type", content_type)
                                .body(bytes.to_vec())
                                .unwrap(),
                            Err(_) => Response::builder()
                                .status(500)
                                .body("Error".into())
                                .unwrap(),
                        }
                    },
                    Err(_) => Response::builder()
                        .status(404)
                        .body("Not found".into())
                        .unwrap(),
                };

                responder.respond(response);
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
                *initial_load.write() = true;

                let mut images = Images::new("http://localhost:3000/image");

                if let Ok(_) = images.fetch().await {
                    *images_state.write() = Some(images);
                }

                *is_loading.write() = false;
            });
        }
    });

    use_effect(move || {
        if *initial_load.read() {
            spawn(async move {
                loop {
                    sleep(Duration::from_secs(5)).await;

                    let current_images = images_state.read().clone();

                    if let Some(mut images) = current_images {
                        if let Ok(has_new_images) = images.fetch().await {
                            if has_new_images {
                                *images_state.write() = Some(images);
                            }
                        }
                    }
                }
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
            if images.has_more_images() {
                images.get_next_images(10);
                *images_state.write() = Some(images);
            }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_images_has_more_logic() {
        let mut images = Images::new("http://test.com");

        assert!(!images.has_more_images());

        images.full_list = vec![1, 2, 3];
        assert!(images.has_more_images());

        images.current_index = 3;
        assert!(!images.has_more_images());
    }
}
