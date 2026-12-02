use dioxus::prelude::*;
use crate::i18n::tr;

use crate::components::{BackLink, ChoiceRow, MediaTile, Section, TabStrip, Toast};
use crate::me_state::{use_me, Background};
use crate::mock;
use crate::Route;

/// Pick your profile icon and banner from your VRChat gallery, and set the profile
/// background (default, solid color, or gradient). All three need VRC+.
#[component]
pub fn ProfileMedia() -> Element {
    let mut me = use_me();
    let tab = use_signal(|| 0usize);
    let mut toast = use_signal(|| None::<String>);

    let start_bg = me.peek().background.clone();
    let mut bg_kind = use_signal(|| match start_bg {
        Background::Default => 0usize,
        Background::Solid(_) => 1,
        Background::Gradient { .. } => 2,
    });
    let mut solid = use_signal(|| match &start_bg {
        Background::Solid(c) => c.clone(),
        _ => "#7896ce".to_string(),
    });
    let mut top = use_signal(|| match &start_bg {
        Background::Gradient { top, .. } => top.clone(),
        _ => "#7896ce".to_string(),
    });
    let mut bottom = use_signal(|| match &start_bg {
        Background::Gradient { bottom, .. } => bottom.clone(),
        _ => "#16181d".to_string(),
    });

    let draft_bg = match bg_kind() {
        1 => Background::Solid(solid()),
        2 => Background::Gradient { top: top(), bottom: bottom() },
        _ => Background::Default,
    };
    let preview = draft_bg.css();
    let state = me();
    let mut say = move |msg: String| toast.set(Some(msg));

    rsx! {
        BackLink { label: "Me", fallback: Route::Me {} }
        header { class: "page-header", h1 { "Profile images" } }

        if !mock::HAS_VRC_PLUS {
            p { class: "notice", "Icons, banners, and backgrounds need VRC+." }
        }

        TabStrip { items: vec![crate::i18n::tr!("tab-icon"), crate::i18n::tr!("tab-banner"), crate::i18n::tr!("tab-background")], active: tab, fill: true }

        {match tab() {
            0 => rsx! {
                div { class: "media-grid",
                    MediaTile {
                        label: "AV",
                        caption: "Current avatar",
                        selected: state.icon.is_none(),
                        onselect: move |_| me.write().icon = None,
                    }
                    for (id, label) in mock::GALLERY_ICONS {
                        MediaTile {
                            key: "{id}",
                            label: label.chars().take(2).collect::<String>().to_uppercase(),
                            caption: label,
                            selected: state.icon == Some(id),
                            onselect: move |_| me.write().icon = Some(id),
                        }
                    }
                }
                button { class: "btn block", onclick: move |_| say(tr!("toast-upload-unavailable")), "Upload an icon" }
                p { class: "hint", "Square image, at least 256 × 256." }
            },
            1 => rsx! {
                div { class: "media-grid wide",
                    MediaTile {
                        label: "—",
                        caption: "None",
                        wide: true,
                        selected: state.banner.is_none(),
                        onselect: move |_| me.write().banner = None,
                    }
                    for (id, label) in mock::GALLERY_PHOTOS {
                        MediaTile {
                            key: "{id}",
                            label: label,
                            caption: label,
                            wide: true,
                            selected: state.banner == Some(id),
                            onselect: move |_| me.write().banner = Some(id),
                        }
                    }
                }
                button { class: "btn block", onclick: move |_| say(tr!("toast-upload-unavailable")), "Upload a banner" }
                p { class: "hint", "Wide image, 16:9 works best." }
            },
            _ => rsx! {
                div { class: "bg-preview", style: "background: {preview};", "aria-label": "Background preview",
                    span { "Preview" }
                }
                Section { title: "Background",
                    for (i, label) in ["Default", "Solid color", "Gradient"].into_iter().enumerate() {
                        ChoiceRow { key: "{label}", label, selected: bg_kind() == i, onselect: move |_| bg_kind.set(i) }
                    }
                }
                if bg_kind() == 1 {
                    div { class: "section fields",
                        label { class: "field color-field",
                            span { "Color" }
                            input { r#type: "color", value: "{solid}", oninput: move |e| solid.set(e.value()) }
                        }
                    }
                }
                if bg_kind() == 2 {
                    div { class: "section fields",
                        label { class: "field color-field",
                            span { "Top" }
                            input { r#type: "color", value: "{top}", oninput: move |e| top.set(e.value()) }
                        }
                        label { class: "field color-field",
                            span { "Bottom" }
                            input { r#type: "color", value: "{bottom}", oninput: move |e| bottom.set(e.value()) }
                        }
                    }
                }
                button {
                    class: "btn primary block",
                    onclick: move |_| {
                        me.write().background = draft_bg.clone();
                        say(tr!("toast-background-saved"));
                    },
                    "Apply background"
                }
            },
        }}

        Toast { msg: toast }
    }
}
