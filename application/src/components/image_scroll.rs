use crate::loader::Image;
use dioxus::prelude::*;
use std::rc::Rc;

#[component]
pub fn ImageScroll(
    images: Rc<Vec<Image>>,
    on_load: EventHandler<()>,
    is_loading: bool,
    has_more_images: bool,
) -> Element {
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
                        on_load.call(());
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
