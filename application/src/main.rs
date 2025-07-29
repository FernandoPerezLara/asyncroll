// use components::ImageScroll;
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
    let images_resource = use_resource(|| async move {
        let mut images = Images::new("http://localhost:3000/image");

        match images.fetch().await {
            Ok(_) => {
                images.get_image(0, 10);

                Some(images)
            },
            Err(e) => {
                eprintln!("Error fetching images: {e}");
                None
            },
        }
    });

    rsx! {
        document::Link { rel: "stylesheet", href: MAIN_STYLE },

        match &*images_resource.read_unchecked() {
            Some(Some(images)) => {
                rsx! {
                    div {
                        // ImageScroll { images: &images.images }

                        for image in &images.images {
                            img {
                                key: image.id.to_string(),
                                src: "{image.url.as_ref().unwrap()}"
                            }
                        }
                    }
                }
            },
            Some(None) => rsx! {
                div { "Error loading images" }
            },
            None => rsx! {
                div { "Loading..." }
            }
        }
    }
}
