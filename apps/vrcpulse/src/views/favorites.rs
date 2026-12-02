use dioxus::prelude::*;
use crate::i18n::tr;

use crate::components::{ActionSheet, BackLink, EmptyState, SheetAction, TabStrip, Thumb, Toast};
use crate::mock::{self, FavKind};
use crate::Route;

const KINDS: [FavKind; 3] = [FavKind::Friends, FavKind::Worlds, FavKind::Avatars];

#[derive(Clone, PartialEq)]
struct FavGroup {
    id: &'static str,
    kind: FavKind,
    name: String,
    items: Vec<&'static str>,
    limit: u32,
}

/// Favorite friends, worlds, and avatars in their VRChat favorite groups. Edit mode
/// lets you remove items or move them to another group.
#[component]
pub fn Favorites() -> Element {
    let tab = use_signal(|| 0usize);
    let mut editing = use_signal(|| false);
    let mut toast = use_signal(|| None::<String>);
    let mut groups = use_signal(|| {
        mock::favorite_groups()
            .into_iter()
            .map(|g| FavGroup { id: g.id, kind: g.kind, name: g.name.to_string(), items: g.items.to_vec(), limit: g.limit })
            .collect::<Vec<_>>()
    });
    let mut moving = use_signal(|| None::<(usize, &'static str)>);
    let mut move_open = use_signal(|| false);

    let kind = KINDS[tab()];
    let shown: Vec<(usize, FavGroup)> = groups().into_iter().enumerate().filter(|(_, g)| g.kind == kind).collect();
    let targets: Vec<SheetAction> = match moving() {
        Some((from, _)) => shown.iter().filter(|(i, _)| *i != from).map(|(_, g)| SheetAction::new(g.id, g.name.clone())).collect(),
        None => vec![],
    };

    rsx! {
        BackLink { label: "Me", fallback: Route::Me {} }
        header { class: "page-header",
            h1 { "Favorites" }
            button { class: "link-btn", onclick: move |_| editing.toggle(), if editing() { "Done" } else { "Edit" } }
        }
        TabStrip { items: vec![crate::i18n::tr!("tab-friends"), crate::i18n::tr!("tab-worlds"), crate::i18n::tr!("tab-avatars")], active: tab, fill: true }

        for (gi, g) in shown {
            section { key: "{gi}", class: "section",
                div { class: "section-head",
                    span { class: "section-title", "{g.name}" }
                    span { class: "section-note muted-note", "{g.items.len()}/{g.limit}" }
                }
                div { class: "list",
                    if g.items.is_empty() {
                        div { class: "row static", span { class: "row-main muted", "Empty" } }
                    }
                    for id in g.items.clone() {
                        if let Some((title, initials, to)) = item(kind, id) {
                            div { key: "{id}", class: "row static",
                                Thumb { label: initials, class: if kind == FavKind::Friends { "round".to_string() } else { String::new() } }
                                Link { class: "row-main row-title", to, "{title}" }
                                if editing() {
                                    button {
                                        class: "link-btn",
                                        onclick: move |_| { moving.set(Some((gi, id))); move_open.set(true); },
                                        "Move"
                                    }
                                    button {
                                        class: "link-btn danger",
                                        onclick: move |_| {
                                            groups.write()[gi].items.retain(|x| *x != id);
                                            toast.set(Some(tr!("toast-demo-action", action: tr!("toast-removed", name: title.clone()))));
                                        },
                                        "Remove"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        if groups.read().iter().all(|g| g.kind != kind) {
            EmptyState { text: "No favorite groups." }
        }

        ActionSheet {
            open: move_open,
            title: "Move to",
            actions: targets,
            onpick: move |action: SheetAction| {
                if let Some((from, id)) = moving() {
                    let mut list = groups.write();
                    if let Some(to) = list.iter().position(|g| g.kind == kind && g.id == action.id) {
                        list[from].items.retain(|x| *x != id);
                        list[to].items.push(id);
                    }
                    drop(list);
                    toast.set(Some(tr!("toast-demo-action", action: tr!("toast-moved-to", name: action.label))));
                }
                moving.set(None);
            },
        }
        Toast { msg: toast }
    }
}

/// Title, initials, and link for one favorite.
fn item(kind: FavKind, id: &str) -> Option<(String, String, Route)> {
    match kind {
        FavKind::Friends => mock::user(id).map(|u| (u.name.to_string(), u.initials(), Route::UserDetail { id: u.id.to_string() })),
        FavKind::Worlds => mock::world(id).map(|w| (w.name.to_string(), w.initials(), Route::WorldDetail { id: w.id.to_string() })),
        FavKind::Avatars => mock::avatar(id).map(|a| (a.name.to_string(), a.initials(), Route::AvatarDetail { id: a.id.to_string() })),
    }
}
