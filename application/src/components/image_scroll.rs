use crate::loader::Image;
use dioxus::prelude::*;
use std::rc::Rc;

#[component]
pub fn ImageScroll(images: Rc<Vec<Image>>) -> Element {
    rsx! {
        div {
            scroll_behavior: "smooth",
            "data-scroll-direction": "vertical",

            for image in images.iter() {
                img {
                    key: "{image.id}",
                    src: "{image.url.as_ref().unwrap()}",
                    alt: "{image.name}",

                    // onvisible: move |_| {
                    //     println!("Visible: {}", image.id);
                    // },
                }
            }
        }
    }
}
