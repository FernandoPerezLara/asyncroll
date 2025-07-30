use crate::loader::Image;
use dioxus::prelude::*;
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

#[component]
pub fn ImageScroll(
    images: Rc<Vec<Image>>,
    on_load: EventHandler<()>,
    is_loading: bool,
    has_more_images: bool,
) -> Element {
    let mut last_trigger_time = use_signal(|| 0u64);

    rsx! {
        div {
            scroll_behavior: "smooth",
            "data-scroll-direction": "vertical",

            for image in images.iter() {
                img {
                    key: "{image.id}",
                    src: "{image.url.as_ref().unwrap()}",
                    alt: "{image.name}",
                }
            }

            if has_more_images && !is_loading {
                div {
                    onvisible: move |_| {
                        let now = SystemTime::now()
                            .duration_since(UNIX_EPOCH)
                            .unwrap()
                            .as_millis() as u64;

                        let last_time = *last_trigger_time.read();

                        // on_load.call(());
                        if now - last_time > 1000 {
                            println!("Trigger visible, loading more images");
                            *last_trigger_time.write() = now;
                            on_load.call(());
                        }
                    }
                },

                "Loading more images..."
            }

            if is_loading {
                div {
                    "Loading..."
                }
            }

            if !has_more_images {
                div {
                    "There are no more images"
                }
            }
        }
    }
}
