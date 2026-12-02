use dioxus::prelude::*;

/// A panel that slides up from the bottom over a dimmed page. Tapping outside or
/// "Close" dismisses it. Holds editors and pickers so pages stay short.
#[component]
pub fn BottomSheet(open: Signal<bool>, title: String, children: Element) -> Element {
    let mut open = open;
    if !open() {
        return rsx! {};
    }
    rsx! {
        div { class: "sheet-backdrop", onclick: move |_| open.set(false),
            div {
                class: "sheet",
                role: "dialog",
                "aria-modal": "true",
                "aria-label": "{title}",
                onclick: move |e| e.stop_propagation(),
                div { class: "sheet-head",
                    span { class: "sheet-title", "{title}" }
                    button { class: "link-btn", onclick: move |_| open.set(false), "Close" }
                }
                div { class: "sheet-body", {children} }
            }
        }
    }
}

/// One choice in an `ActionSheet`.
#[derive(Clone, PartialEq, Debug)]
pub struct SheetAction {
    pub id: String,
    pub label: String,
    pub danger: bool,
}

impl SheetAction {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self { id: id.into(), label: label.into(), danger: false }
    }

    pub fn danger(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self { danger: true, ..Self::new(id, label) }
    }
}

/// A menu of actions in a bottom sheet (the mobile form of VRCX's "…" dropdowns).
/// `onpick` gets the selected action after the sheet closes. Dispatch on its ID.
#[component]
pub fn ActionSheet(
    open: Signal<bool>,
    title: String,
    actions: Vec<SheetAction>,
    onpick: EventHandler<SheetAction>,
) -> Element {
    let mut open = open;
    rsx! {
        BottomSheet { open, title,
            div { class: "list",
                {actions.into_iter().map(|a| {
                    let action = a.clone();
                    rsx! {
                        button {
                            key: "{a.id}",
                            class: if a.danger { "row action danger" } else { "row action" },
                            onclick: move |_| {
                                open.set(false);
                                onpick.call(action.clone());
                            },
                            span { class: "row-main", "{a.label}" }
                        }
                    }
                })}
            }
        }
    }
}

/// Asks before a destructive or hard-to-undo action (leave group, unfriend, unpublish).
#[component]
pub fn ConfirmSheet(
    open: Signal<bool>,
    title: String,
    message: String,
    confirm_label: String,
    #[props(default)] danger: bool,
    onconfirm: EventHandler<()>,
) -> Element {
    let mut open = open;
    rsx! {
        BottomSheet { open, title,
            p { class: "lead sheet-text", "{message}" }
            div { class: "sheet-actions",
                button { class: "btn", onclick: move |_| open.set(false), "Cancel" }
                button {
                    class: if danger { "btn danger" } else { "btn primary" },
                    onclick: move |_| {
                        open.set(false);
                        onconfirm.call(());
                    },
                    "{confirm_label}"
                }
            }
        }
    }
}
