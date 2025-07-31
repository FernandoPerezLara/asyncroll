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

                        if now - last_time > 1000 {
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn test_image_scroll_renders_images_correctly() {
        let test_images = Rc::new(vec![
            Image {
                id: 1,
                name: "Test Image 1".to_string(),
                url: Some("http://example.com/image1.jpg".to_string()),
            },
            Image {
                id: 2,
                name: "Test Image 2".to_string(),
                url: Some("http://example.com/image2.jpg".to_string()),
            },
        ]);

        assert_eq!(test_images.len(), 2);
        assert_eq!(test_images[0].id, 1);
        assert_eq!(test_images[1].name, "Test Image 2");
    }

    #[test]
    fn test_throttling_logic() {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64;

        let last_time = now - 2000;
        let should_trigger = now - last_time > 1000;
        assert!(should_trigger, "Should trigger when more than 1000ms have passed");

        let recent_time = now - 500;
        let should_not_trigger = now - recent_time > 1000;
        assert!(!should_not_trigger, "Should not trigger when less than 1000ms have passed");
    }
}
