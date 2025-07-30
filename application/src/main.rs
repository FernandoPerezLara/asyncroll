use components::ImageScroll;
use dioxus::prelude::*;
use loader::Images;

mod components;
mod loader;

static MAIN_STYLE: Asset = asset!("/assets/main.css");

fn main() {
    dioxus::launch(App);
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
                        images.get_image(0, 10);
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

            let current_index = images.current_index;
            images.get_image(current_index, 10);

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
