use dioxus::prelude::*;

static MAIN_STYLE: Asset = asset!("/assets/main.css");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Link { rel: "stylesheet", href: MAIN_STYLE },

        scrollable_list {}
    }
}

fn scrollable_list() -> Element {
    rsx! {
        div {
            for i in 1..=50 {
                div {
                    key: i.to_string(),
                    "Element #{i}"
                }
            }
        }
    }
}
