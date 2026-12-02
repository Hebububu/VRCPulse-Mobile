//! Bottom-sheet editors shared by several pages.

use dioxus::prelude::*;

use crate::components::{BottomSheet, CheckRow, ChoiceRow};
use crate::mock::{self, Membership, Place};

/// Edit a user's VRChat note (synced to the account) and local memo (this device only).
/// Edits are drafts until Save, so Close throws them away.
#[component]
pub fn NoteMemoSheet(open: Signal<bool>, name: String, note: Signal<String>, memo: Signal<String>, onsave: EventHandler<()>) -> Element {
    let mut open = open;
    let mut note = note;
    let mut memo = memo;
    let mut draft_note = use_signal(String::new);
    let mut draft_memo = use_signal(String::new);

    // Reset drafts from the saved values each time the sheet opens.
    use_effect(move || {
        if open() {
            draft_note.set(note.peek().clone());
            draft_memo.set(memo.peek().clone());
        }
    });

    rsx! {
        BottomSheet { open, title: "Note and memo for {name}",
            div { class: "fields",
                label { class: "field",
                    span { "Note" }
                    textarea {
                        rows: "3",
                        maxlength: "256",
                        value: "{draft_note}",
                        oninput: move |e| draft_note.set(e.value()),
                    }
                    p { class: "hint", "Saved to your VRChat account. Shows in the game too." }
                }
                label { class: "field",
                    span { "Memo" }
                    textarea {
                        rows: "3",
                        value: "{draft_memo}",
                        oninput: move |e| draft_memo.set(e.value()),
                    }
                    p { class: "hint", "Kept on this phone only." }
                }
                button {
                    class: "btn primary block",
                    onclick: move |_| {
                        note.set(draft_note());
                        memo.set(draft_memo());
                        open.set(false);
                        onsave.call(());
                    },
                    "Save"
                }
            }
        }
    }
}

/// Pick an invite message (or none) and send. Used for invites, invite requests,
/// and replies. `onsend` gets the message text, empty for "no message".
#[component]
pub fn InviteSheet(open: Signal<bool>, title: String, action_label: String, onsend: EventHandler<String>) -> Element {
    let mut open = open;
    let mut templates = use_signal(|| mock::invite_messages().into_iter().map(String::from).collect::<Vec<_>>());
    let mut chosen = use_signal(|| None::<usize>);
    let mut editing = use_signal(|| false);
    let mut draft = use_signal(String::new);

    rsx! {
        BottomSheet { open, title,
            div { class: "list",
                ChoiceRow {
                    label: "No message",
                    selected: chosen().is_none(),
                    onselect: move |_| { chosen.set(None); editing.set(false); },
                }
                for (i, text) in templates().into_iter().enumerate() {
                    ChoiceRow {
                        key: "{i}",
                        label: text,
                        selected: chosen() == Some(i),
                        onselect: move |_| { chosen.set(Some(i)); editing.set(false); },
                    }
                }
            }
            if let Some(i) = chosen() {
                if editing() {
                    div { class: "fields",
                        label { class: "field",
                            span { "Edit template" }
                            input {
                                r#type: "text",
                                maxlength: "64",
                                value: "{draft}",
                                oninput: move |e| draft.set(e.value()),
                            }
                            p { class: "hint", "VRChat lets you change each template about once an hour." }
                        }
                        button {
                            class: "btn block",
                            onclick: move |_| {
                                templates.write()[i] = draft();
                                editing.set(false);
                            },
                            "Save template"
                        }
                    }
                } else {
                    button {
                        class: "link-btn sheet-link",
                        onclick: move |_| {
                            draft.set(templates.read()[i].clone());
                            editing.set(true);
                        },
                        "Edit this template"
                    }
                }
            }
            div { class: "sheet-actions",
                button {
                    class: "btn primary block",
                    onclick: move |_| {
                        let msg = chosen().map(|i| templates.read()[i].clone()).unwrap_or_default();
                        open.set(false);
                        onsend.call(msg);
                    },
                    "{action_label}"
                }
            }
        }
    }
}

/// Create a new instance of a world, then optionally invite friends to it.
/// `oncreate` gets a short summary such as "Friends+ · Japan · invited 2".
#[component]
pub fn NewInstanceSheet(open: Signal<bool>, world_name: String, oncreate: EventHandler<String>) -> Element {
    let mut open = open;
    let mut access = use_signal(|| vrc_protocol::Access::FriendsPlus);
    let mut region = use_signal(|| 3usize);
    let mut group = use_signal(|| None::<&'static str>);
    let mut invite = use_signal(Vec::<&'static str>::new);

    let my_groups: Vec<_> = mock::groups()
        .into_iter()
        .filter(|g| matches!(g.membership, Membership::Owner | Membership::Member))
        .collect();
    let online: Vec<_> = mock::friends().into_iter().filter(|f| !matches!(f.place, Place::Offline)).collect();
    let is_group = access() == vrc_protocol::Access::Group;
    let can_create = !is_group || group().is_some();

    rsx! {
        BottomSheet { open, title: "New instance of {world_name}",
            div { class: "section",
                div { class: "section-head", span { class: "section-title", "Who can join" } }
                div { class: "list",
                    for a in mock::INSTANCE_ACCESS {
                        ChoiceRow {
                            key: "{a:?}",
                            label: crate::i18n::render(&crate::i18n::access_label(a)),
                            selected: access() == a,
                            onselect: move |_| access.set(a),
                        }
                    }
                }
            }
            if is_group {
                div { class: "section",
                    div { class: "section-head", span { class: "section-title", "Group" } }
                    div { class: "list",
                        for g in my_groups {
                            ChoiceRow {
                                key: "{g.id}",
                                label: g.name,
                                selected: group() == Some(g.id),
                                onselect: move |_| group.set(Some(g.id)),
                            }
                        }
                    }
                }
            }
            div { class: "section",
                div { class: "section-head", span { class: "section-title", "Region" } }
                div { class: "list",
                    for (i, r) in mock::REGIONS.into_iter().enumerate() {
                        ChoiceRow { key: "{r}", label: r, selected: region() == i, onselect: move |_| region.set(i) }
                    }
                }
            }
            div { class: "section",
                div { class: "section-head",
                    span { class: "section-title", "Invite friends" }
                    span { class: "section-note", "{invite.read().len()} chosen" }
                }
                div { class: "list",
                    for f in online {
                        CheckRow {
                            key: "{f.id}",
                            label: f.name,
                            sub: f.place.label(),
                            checked: invite.read().contains(&f.id),
                            ontoggle: move |_| {
                                let mut list = invite.write();
                                match list.iter().position(|id| *id == f.id) {
                                    Some(pos) => { list.remove(pos); }
                                    None => list.push(f.id),
                                }
                            },
                        }
                    }
                }
            }
            button {
                class: "btn primary block",
                disabled: !can_create,
                onclick: move |_| {
                    let n = invite.read().len();
                    let label = crate::i18n::render(&crate::i18n::access_label(access()));
                    let mut summary = format!("{} · {}", label, mock::REGIONS[region()]);
                    if n > 0 {
                        summary.push_str(&format!(" · invited {n}"));
                    }
                    invite.write().clear();
                    open.set(false);
                    oncreate.call(summary);
                },
                "Create and launch"
            }
        }
    }
}
