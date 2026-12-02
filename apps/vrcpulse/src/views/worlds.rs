//! My worlds (worlds you uploaded) and the world detail page.

use dioxus::prelude::*;
use crate::i18n::tr;

use crate::components::{
    ActionSheet, BackLink, BottomSheet, CheckRow, ConfirmSheet, EmptyState, EntityHeader, EntityRow, InviteSheet,
    KeyValue, NewInstanceSheet, Section, SheetAction, TabStrip, TagChips, Toast,
};
use crate::mock::{self, WorldInstance};
use crate::views::avatars::CONTENT_TAGS;
use crate::Route;

/// Worlds you uploaded, published ones first.
#[component]
pub fn MyWorlds() -> Element {
    let mut list: Vec<_> = mock::worlds().into_iter().filter(|w| w.mine).collect();
    list.sort_by_key(|w| !w.published);

    rsx! {
        BackLink { label: "Me", fallback: Route::Me {} }
        header { class: "page-header", h1 { "Worlds" } }
        if list.is_empty() {
            EmptyState { text: "You haven't uploaded a world yet.", hint: "Worlds you upload from Unity show here." }
        }
        div { class: "list",
            for w in list {
                EntityRow {
                    key: "{w.id}",
                    to: Route::WorldDetail { id: w.id.to_string() },
                    title: w.name,
                    initials: w.initials(),
                    subtitle: if w.published { format!("Public · {} visits", w.visits) } else { "Private".to_string() },
                    meta: if w.id == mock::HOME_WORLD { "Home" } else { "" },
                }
            }
        }
    }
}

/// One world: open instances, info, your visits, and (for your own) management.
#[component]
pub fn WorldDetail(id: String) -> Element {
    rsx! {
        WorldPage { key: "{id}", id: id.clone() }
    }
}

#[component]
fn WorldPage(id: String) -> Element {
    let found = mock::world(&id);
    let tab = use_signal(|| 0usize);
    let mut toast = use_signal(|| None::<String>);
    let mut home = use_signal(|| id == mock::HOME_WORLD);
    let mut published = use_signal(|| found.as_ref().is_some_and(|w| w.published));
    let mut name = use_signal(|| found.as_ref().map(|w| w.name.to_string()).unwrap_or_default());
    let mut description = use_signal(|| found.as_ref().map(|w| w.description.to_string()).unwrap_or_default());
    let mut capacity = use_signal(|| found.as_ref().map(|w| w.capacity.to_string()).unwrap_or_default());
    let mut tags = use_signal(|| found.as_ref().map(|w| w.tags.join(", ")).unwrap_or_default());
    let mut content_tags = use_signal(Vec::<&'static str>::new);
    let mut picked = use_signal(|| None::<WorldInstance>);
    let mut new_open = use_signal(|| false);
    let mut more_open = use_signal(|| false);
    let mut instance_open = use_signal(|| false);
    let mut invite_open = use_signal(|| false);
    let mut edit_open = use_signal(|| false);
    let mut tags_open = use_signal(|| false);
    let mut publish_open = use_signal(|| false);
    let mut fav_open = use_signal(|| false);

    let Some(w) = found else {
        return rsx! {
            BackLink { label: "Back", fallback: Route::MyWorlds {} }
            EmptyState { text: "This world wasn't found." }
        };
    };

    let mut say = move |msg: String| toast.set(Some(tr!("toast-demo-action", action: msg)));

    let mut badges: Vec<String> = w.platforms.iter().map(|p| p.to_string()).collect();
    if w.mine {
        badges.push(if published() { "Public".into() } else { "Private".into() });
    }
    if home() {
        badges.push("Home".into());
    }

    let mut actions = vec![
        SheetAction::new("favorite", "Add to favorites"),
        SheetAction::new("toggle-home", if home() { "Reset home" } else { "Make home" }),
        SheetAction::new("previous-instances", "Show previous instances"),
        SheetAction::new("share", "Share link"),
    ];
    if w.mine {
        actions.push(SheetAction::danger("toggle-published", if published() { "Unpublish" } else { "Publish" }));
    }
    let fav_groups: Vec<SheetAction> = mock::favorite_groups()
        .into_iter()
        .filter(|g| g.kind == mock::FavKind::Worlds)
        .map(|g| SheetAction::new(g.id, g.name))
        .collect();
    let instance_title = picked().map(|i| format!("{} · {}", i.access, i.region)).unwrap_or_default();

    rsx! {
        BackLink { label: "Back", fallback: Route::MyWorlds {} }
        EntityHeader {
            title: name(),
            initials: w.initials(),
            subtitle: "by {w.author} · up to {capacity} people",
            badges,
            banner: true,
        }

        div { class: "btn-row",
            button { class: "btn primary", onclick: move |_| new_open.set(true), "New instance" }
            button {
                class: "btn",
                onclick: move |_| { home.toggle(); say(if home() { tr!("toast-home-set") } else { tr!("toast-home-reset") }); },
                if home() { "Home ✓" } else { "Make home" }
            }
            button { class: "btn more", "aria-label": "More actions", onclick: move |_| more_open.set(true), "•••" }
        }

        TabStrip { items: vec![crate::i18n::tr!("tab-instances"), crate::i18n::tr!("tab-info"), crate::i18n::tr!("tab-visits")], active: tab, fill: true }

        {match tab() {
            0 => rsx! {
                if w.instances.is_empty() {
                    EmptyState { text: "No open instances you can see.", hint: "Start one with New instance." }
                }
                div { class: "list",
                    for inst in w.instances.clone() {
                        button {
                            key: "{inst.id}",
                            class: "row",
                            onclick: {
                                let inst = inst.clone();
                                move |_| { picked.set(Some(inst.clone())); instance_open.set(true); }
                            },
                            div { class: "row-main",
                                div { class: "row-title", "{inst.access} · {inst.region}" }
                                div { class: "row-sub",
                                    {friends_line(&inst)}
                                }
                            }
                            span { class: "row-meta", "{inst.users}/{inst.capacity}" }
                        }
                    }
                }
            },
            1 => rsx! {
                if !description().is_empty() {
                    p { class: "text-block section", "{description}" }
                }
                Section { title: "Details",
                    KeyValue { label: "Author", value: w.author }
                    KeyValue { label: "Capacity", value: "{capacity}" }
                    KeyValue { label: "Visits", value: w.visits }
                    KeyValue { label: "Favorites", value: w.favorites }
                    KeyValue { label: "Created", value: w.created }
                    KeyValue { label: "Last updated", value: w.updated }
                }
                Section { title: "Tags",
                    TagChips { tags: tags().split(',').map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).collect::<Vec<_>>() }
                }
                if w.mine {
                    Section { title: "Manage",
                        button { class: "row action", onclick: move |_| edit_open.set(true),
                            span { class: "row-main", "Edit details" }
                        }
                        button { class: "row action", onclick: move |_| tags_open.set(true),
                            span { class: "row-main", "Tags and content tags" }
                        }
                        button { class: "row action", onclick: move |_| say(tr!("toast-upload-unavailable")),
                            span { class: "row-main", "Change image" }
                        }
                        button { class: if published() { "row action danger" } else { "row action" }, onclick: move |_| publish_open.set(true),
                            span { class: "row-main", if published() { "Unpublish" } else { "Publish" } }
                        }
                    }
                }
            },
            _ => rsx! {
                if w.visit_history.is_empty() {
                    EmptyState { text: "You haven't visited this world yet." }
                }
                div { class: "list",
                    for (i, v) in w.visit_history.iter().enumerate() {
                        div { key: "{i}", class: "row static", span { class: "row-main", "{v}" } }
                    }
                }
                p { class: "hint", "From what VRCPulse saw while collecting." }
            },
        }}

        NewInstanceSheet {
            open: new_open,
            world_name: name(),
            oncreate: move |summary: String| say(tr!("toast-created", name: summary)),
        }
        ActionSheet {
            open: instance_open,
            title: instance_title,
            actions: vec![SheetAction::new("launch", "Launch in VRChat"), SheetAction::new("invite", "Invite friends here"), SheetAction::new("copy-invite-link", "Copy invite link")],
            onpick: move |action: SheetAction| match action.id.as_str() {
                "invite" => invite_open.set(true),
                _ => say(tr!("toast-demo-preview")),
            },
        }
        InviteSheet {
            open: invite_open,
            title: "Invite friends to this instance",
            action_label: "Send invite",
            onsend: move |_| say(tr!("toast-invites-sent")),
        }
        ActionSheet {
            open: more_open,
            title: name(),
            actions,
            onpick: move |action: SheetAction| match action.id.as_str() {
                "favorite" => fav_open.set(true),
                "toggle-home" => { home.toggle(); say(if home() { tr!("toast-home-set") } else { tr!("toast-home-reset") }); }
                "toggle-published" => publish_open.set(true),
                _ => say(tr!("toast-demo-preview")),
            },
        }
        ActionSheet {
            open: fav_open,
            title: "Add to favorites",
            actions: fav_groups,
            onpick: move |g: SheetAction| say(tr!("toast-added-to", name: g.label)),
        }
        ConfirmSheet {
            open: publish_open,
            title: if published() { "Unpublish this world?" } else { "Publish this world?" },
            message: if published() { "It disappears from search. People with a link can still visit." } else { "It appears in search and on your profile. VRChat may need to review it first." },
            confirm_label: if published() { "Unpublish" } else { "Publish" },
            danger: published(),
            onconfirm: move |_| { published.toggle(); say(tr!("toast-visibility-changed")); },
        }
        BottomSheet { open: edit_open, title: "Edit world",
            div { class: "fields",
                label { class: "field",
                    span { "Name" }
                    input { r#type: "text", value: "{name}", oninput: move |e| name.set(e.value()) }
                }
                label { class: "field",
                    span { "Description" }
                    textarea { rows: "3", value: "{description}", oninput: move |e| description.set(e.value()) }
                }
                label { class: "field",
                    span { "Capacity" }
                    input { r#type: "number", min: "1", max: "80", value: "{capacity}", oninput: move |e| capacity.set(e.value()) }
                }
                button { class: "btn primary block", onclick: move |_| { edit_open.set(false); say(tr!("toast-saved")); }, "Save" }
            }
        }
        BottomSheet { open: tags_open, title: "Tags",
            div { class: "fields",
                label { class: "field",
                    span { "Tags" }
                    input { r#type: "text", value: "{tags}", oninput: move |e| tags.set(e.value()) }
                    p { class: "hint", "Separate with commas." }
                }
            }
            div { class: "section-head sheet-gap", span { class: "section-title", "Content tags" } }
            div { class: "list",
                for t in CONTENT_TAGS {
                    CheckRow {
                        key: "{t}",
                        label: t,
                        checked: content_tags.read().contains(&t),
                        ontoggle: move |_| {
                            let mut list = content_tags.write();
                            match list.iter().position(|x| *x == t) {
                                Some(i) => { list.remove(i); }
                                None => list.push(t),
                            }
                        },
                    }
                }
            }
            button { class: "btn primary block", onclick: move |_| { tags_open.set(false); say(tr!("toast-tags-saved")); }, "Save" }
        }
        Toast { msg: toast }
    }
}

/// "Alice, Bob here" or "No friends here".
fn friends_line(inst: &WorldInstance) -> String {
    let names: Vec<&str> = inst.friends.iter().filter_map(|id| mock::user(id)).map(|f| f.name).collect();
    if names.is_empty() {
        "No friends here".to_string()
    } else {
        format!("{} here", names.join(", "))
    }
}
