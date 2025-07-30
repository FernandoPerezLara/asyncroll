use components::ImageScroll;
use dioxus::{html::u::is, prelude::*};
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

    let _ = use_resource(move || async move {
        if *initial_load.read() {
            return;
        }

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

    rsx! {
        document::Link { rel: "stylesheet", href: MAIN_STYLE },

        match &*images_state.read() {
            Some(images) => {
                rsx! {
                    ImageScroll {
                        images: images.images.clone(),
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

    // let images_resource = use_resource(|| async move {
    //     let mut images = Images::new("http://localhost:3000/image");

    //     match images.fetch().await {
    //         Ok(_) => {
    //             images.get_image(0, 10);

    //             Some(images)
    //         },
    //         Err(e) => {
    //             eprintln!("Error fetching images: {e}");
    //             None
    //         },
    //     }
    // });

    // rsx! {
    //     document::Link { rel: "stylesheet", href: MAIN_STYLE },

    //     match &*images_resource.read_unchecked() {
    //         Some(Some(images)) => {
    //             rsx! {
    //                 div {
    //                     ImageScroll { images: images.images.clone() }
    //                 }
    //             }
    //         },
    //         Some(None) => rsx! {
    //             div { "Error loading images" }
    //         },
    //         None => rsx! {
    //             div { "Loading..." }
    //         }
    //     }
    // }
}
