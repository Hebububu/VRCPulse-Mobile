use dioxus::prelude::*;
use crate::i18n::tr;

use crate::components::{BackLink, EmptyState, TabStrip, Toast};
use crate::mock::{self, ModerationKind};
use crate::Route;

/// Everyone you blocked, muted, or changed avatar settings for, with undo.
#[component]
pub fn Moderation() -> Element {
    let filter = use_signal(|| 0usize);
    let mut entries = use_signal(mock::moderations);
    let mut toast = use_signal(|| None::<String>);

    let shown: Vec<_> = entries()
        .into_iter()
        .filter(|e| match filter() {
            1 => e.kind == ModerationKind::Blocked,
            2 => e.kind == ModerationKind::Muted,
            3 => !matches!(e.kind, ModerationKind::Blocked | ModerationKind::Muted),
            _ => true,
        })
        .collect();

    rsx! {
        BackLink { label: "Me", fallback: Route::Me {} }
        header { class: "page-header", h1 { "Blocked and muted" } }
        TabStrip { items: vec![crate::i18n::tr!("tab-all"), crate::i18n::tr!("tab-blocked"), crate::i18n::tr!("tab-muted"), crate::i18n::tr!("tab-avatar")], active: filter, fill: true }

        if shown.is_empty() {
            EmptyState { text: "Nobody here." }
        }
        div { class: "list",
            for e in shown {
                div { key: "{e.user}:{e.kind:?}", class: "row static",
                    div { class: "row-main",
                        div { class: "row-title", "{e.user}" }
                        div { class: "row-sub", "{e.kind.label()} · since {e.since}" }
                    }
                    button {
                        class: "btn small",
                        onclick: move |_| {
                            entries.write().retain(|x| !(x.user == e.user && x.kind == e.kind));
                            toast.set(Some(tr!("toast-demo-action", action: tr!("toast-moderation-undone", name: e.user))));
                        },
                        "Undo"
                    }
                }
            }
        }
        p { class: "hint", "Blocks and mutes apply everywhere in VRChat. Avatar settings apply only to what you see." }
        Toast { msg: toast }
    }
}
