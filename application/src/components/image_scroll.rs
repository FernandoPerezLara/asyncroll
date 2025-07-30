use crate::loader::Image;
use dioxus::prelude::*;
use std::rc::Rc;

#[component]
pub fn ImageScroll(images: Rc<Vec<Image>>, on_load: EventHandler<()>, is_loading: bool) -> Element {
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

            if !is_loading {
                div {
                    onvisible: move |_| {
                        on_load.call(());
                    }
                }

                "Cargando más imágenes"
            } else {
                div {
                    "Cargando..."
                }
            }
        }
    }
}
