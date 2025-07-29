// use components::ImageScroll;
use loader::Images;
use dioxus::prelude::*;

mod components;
mod loader;

static MAIN_STYLE: Asset = asset!("/assets/main.css");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
     let images_resource = use_resource(|| async move {
        let mut images = Images::new();

        match images.fetch("http://localhost:3000/image").await {
            Ok(_) => {
                images.get_image(0, 10);

                Some(images)
            },
            Err(e) => {
                eprintln!("Error fetching images: {e}");
                None
            }
        }
    });

    rsx! {
        document::Link { rel: "stylesheet", href: MAIN_STYLE },

        match &*images_resource.read_unchecked() {
            Some(Some(images)) => {
                println!("{:?}", images.images);

                rsx! {
                    div {
                        // ImageScroll { images: &images.images }

                        for image in &images.images {
                            p {
                                "{image.name}"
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
