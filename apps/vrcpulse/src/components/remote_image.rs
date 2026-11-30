use std::collections::HashSet;

use dioxus::prelude::*;
use vrc_protocol::{classify, image::shape_name, thumb_size};

use crate::mock::Status;

/// Picture URLs that failed to load this session, so they are never requested again
/// (eng review C10). One per app, created next to the other providers.
#[derive(Clone, Copy, PartialEq)]
pub struct ImageState {
    failed: Signal<HashSet<String>>,
}

/// Call once in `App`.
pub fn use_image_provider() -> ImageState {
    use_context_provider(|| ImageState { failed: Signal::new_in_scope(HashSet::new(), ScopeId::ROOT) })
}

/// The one round person picture (eng review D7): the photo when there is a URL that
/// hasn't failed, the initials otherwise, plus a status dot. Rows ask for 128 px,
/// the profile header for 256 px.
#[component]
pub fn RemoteImage(
    #[props(default)] url: Option<String>,
    initials: String,
    status: Status,
    #[props(default = false)] large: bool,
) -> Element {
    let mut images = use_context::<ImageState>();
    let size = if large { "avatar avatar-lg" } else { "avatar" };
    let src = url
        .filter(|u| !u.is_empty())
        .map(|u| thumb_size(&u, if large { 256 } else { 128 }))
        .filter(|u| !images.failed.read().contains(u));
    rsx! {
        div { class: "{size}",
            if let Some(src) = src {
                img {
                    class: "avatar-img",
                    src: "{src}",
                    alt: "",
                    loading: "lazy",
                    decoding: "async",
                    referrerpolicy: "no-referrer",
                    onerror: move |_| {
                        // Shape only: settles which URL kinds need the session cookie.
                        dioxus::logger::tracing::info!("picture failed to load (shape={})", shape_name(classify(&src)));
                        images.failed.write().insert(src.clone());
                    },
                }
            } else {
                span { "{initials}" }
            }
            div { class: "status-dot {status.class()}" }
        }
    }
}
