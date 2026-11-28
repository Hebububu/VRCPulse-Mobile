use dioxus::prelude::*;

use crate::components::{BackLink, ChoiceRow, Section, Toast};
use crate::me_state::use_me;
use crate::mock::{self, Status};
use crate::Route;

const MAX_LINKS: usize = 3;

/// Edit your status, status text, presets, pronouns, bio, and bio links.
/// Changes are drafts until Save.
#[component]
pub fn EditProfile() -> Element {
    let mut me = use_me();
    let start = me.peek().clone();
    let mut status = use_signal(|| start.status);
    let mut status_desc = use_signal(|| start.status_desc.clone());
    let mut pronouns = use_signal(|| start.pronouns.clone());
    let mut bio = use_signal(|| start.bio.clone());
    let mut links = use_signal(|| start.bio_links.clone());
    let mut new_link = use_signal(String::new);
    let mut presets = use_signal(mock::status_presets_owned);
    let mut toast = use_signal(|| None::<String>);

    let can_add = links.read().len() < MAX_LINKS && !new_link.read().trim().is_empty();

    rsx! {
        BackLink { label: "Me", fallback: Route::Me {} }
        header { class: "page-header", h1 { "Edit profile" } }

        Section { title: "Status",
            for s in Status::SELECTABLE {
                ChoiceRow {
                    key: "{s.label()}",
                    label: s.label(),
                    selected: status() == s,
                    onselect: move |_| status.set(s),
                    leading: rsx! { span { class: "status-dot inline {s.class()}" } },
                }
            }
        }

        div { class: "section fields",
            label { class: "field",
                span { "Status text" }
                input {
                    r#type: "text",
                    maxlength: "32",
                    value: "{status_desc}",
                    oninput: move |e| status_desc.set(e.value()),
                }
            }
        }

        Section { title: "Presets", note: "Tap to use",
            for (i, (s, text)) in presets().into_iter().enumerate() {
                div { key: "{i}", class: "row",
                    button {
                        class: "row-main row-button",
                        onclick: {
                            let text = text.clone();
                            move |_| { status.set(s); status_desc.set(text.clone()); }
                        },
                        span { class: "status-dot inline {s.class()}" }
                        span { class: "row-title", "{text}" }
                    }
                    button {
                        class: "link-btn",
                        "aria-label": "Remove preset {text}",
                        onclick: move |_| { presets.write().remove(i); },
                        "Remove"
                    }
                }
            }
            button {
                class: "row action",
                onclick: move |_| {
                    let entry = (status(), status_desc());
                    if !presets.read().contains(&entry) {
                        presets.write().push(entry);
                    }
                },
                span { class: "row-main", "Save current status as preset" }
            }
        }

        div { class: "section fields",
            label { class: "field",
                span { "Pronouns" }
                input {
                    r#type: "text",
                    maxlength: "32",
                    value: "{pronouns}",
                    oninput: move |e| pronouns.set(e.value()),
                }
            }
            label { class: "field",
                span { "Bio" }
                textarea {
                    rows: "4",
                    maxlength: "512",
                    value: "{bio}",
                    oninput: move |e| bio.set(e.value()),
                }
            }
        }

        Section { title: "Bio links", note: "{links.read().len()} of {MAX_LINKS}",
            for (i, link) in links().into_iter().enumerate() {
                div { key: "{i}", class: "row static",
                    span { class: "row-main row-title", "{link}" }
                    button {
                        class: "link-btn",
                        "aria-label": "Remove link {link}",
                        onclick: move |_| { links.write().remove(i); },
                        "Remove"
                    }
                }
            }
            if links.read().len() < MAX_LINKS {
                div { class: "row static inline-form",
                    input {
                        class: "inline-input",
                        r#type: "url",
                        placeholder: "Add a link",
                        "aria-label": "New bio link",
                        value: "{new_link}",
                        oninput: move |e| new_link.set(e.value()),
                    }
                    button {
                        class: "link-btn",
                        disabled: !can_add,
                        onclick: move |_| {
                            let link = new_link().trim().to_string();
                            links.write().push(link);
                            new_link.set(String::new());
                        },
                        "Add"
                    }
                }
            }
        }

        button {
            class: "btn primary block",
            onclick: move |_| {
                let mut m = me.write();
                m.status = status();
                m.status_desc = status_desc();
                m.pronouns = pronouns();
                m.bio = bio();
                m.bio_links = links();
                drop(m);
                toast.set(Some("Saved on this device. VRChat sync isn't connected yet.".into()));
            },
            "Save"
        }

        Toast { msg: toast }
    }
}
