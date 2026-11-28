use dioxus::prelude::*;

use crate::Route;

#[component]
pub fn NotFound(segments: Vec<String>) -> Element {
    let path = segments.join("/");
    rsx! {
        div { class: "empty",
            h2 { "Page not found" }
            p { class: "muted", "/{path}" }
            Link { class: "btn", to: Route::Friends {}, "Go to friends" }
        }
    }
}
