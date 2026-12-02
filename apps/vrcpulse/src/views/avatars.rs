//! My avatars (grid of avatars you uploaded) and the avatar detail page.

use dioxus::prelude::*;
use crate::i18n::tr;

use crate::components::{
    ActionSheet, BackLink, BottomSheet, CheckRow, ConfirmSheet, EmptyState, EntityHeader, KeyValue, MediaTile,
    SearchBar, Section, SheetAction, TabStrip, TagChips, Toast,
};
use crate::mock;
use crate::Route;

/// VRChat content tags an uploader can set on an avatar or world.
pub const CONTENT_TAGS: [&str; 5] = ["Sexually suggestive", "Adult language", "Graphic violence", "Excessive gore", "Extreme horror"];

/// Avatars you uploaded, with search, a public/private filter, and sorting.
#[component]
pub fn MyAvatars() -> Element {
    let nav = use_navigator();
    let query = use_signal(String::new);
    let filter = use_signal(|| 0usize);
    let mut by_name = use_signal(|| false);

    let q = query.read().trim().to_lowercase();
    let mut list: Vec<_> = mock::avatars()
        .into_iter()
        .filter(|a| a.mine)
        .filter(|a| match filter() {
            1 => a.public,
            2 => !a.public,
            _ => true,
        })
        .filter(|a| q.is_empty() || a.name.to_lowercase().contains(&q) || a.tags.iter().any(|t| t.contains(&q)))
        .collect();
    if by_name() {
        list.sort_by_key(|a| a.name);
    }

    rsx! {
        BackLink { label: "Me", fallback: Route::Me {} }
        header { class: "page-header",
            h1 { "Avatars" }
            button { class: "link-btn", onclick: move |_| by_name.toggle(),
                if by_name() { "Sort: name" } else { "Sort: updated" }
            }
        }
        SearchBar { value: query, placeholder: "Search your avatars" }
        TabStrip { items: vec![crate::i18n::tr!("tab-all"), crate::i18n::tr!("tab-public"), crate::i18n::tr!("tab-private")], active: filter, fill: true }

        if list.is_empty() {
            EmptyState { text: "No avatars match." }
        }
        div { class: "media-grid",
            for a in list {
                MediaTile {
                    key: "{a.id}",
                    label: a.initials(),
                    caption: a.name,
                    sub: if a.id == mock::CURRENT_AVATAR { "Wearing".to_string() } else if a.public { "Public".to_string() } else { "Private".to_string() },
                    selected: a.id == mock::CURRENT_AVATAR,
                    onselect: move |_| { nav.push(Route::AvatarDetail { id: a.id.to_string() }); },
                }
            }
        }
    }
}

/// One avatar: details, performance, tags, memo, and (for your own) management.
#[component]
pub fn AvatarDetail(id: String) -> Element {
    rsx! {
        AvatarPage { key: "{id}", id: id.clone() }
    }
}

#[component]
fn AvatarPage(id: String) -> Element {
    let found = mock::avatar(&id);
    let tab = use_signal(|| 0usize);
    let mut toast = use_signal(|| None::<String>);
    let mut wearing = use_signal(|| id == mock::CURRENT_AVATAR);
    let mut public = use_signal(|| found.as_ref().is_some_and(|a| a.public));
    let mut blocked = use_signal(|| false);
    let mut memo = use_signal(|| found.as_ref().map(|a| a.memo.to_string()).unwrap_or_default());
    let mut name = use_signal(|| found.as_ref().map(|a| a.name.to_string()).unwrap_or_default());
    let mut description = use_signal(|| found.as_ref().map(|a| a.description.to_string()).unwrap_or_default());
    let mut content_tags = use_signal(Vec::<&'static str>::new);
    let mut more_open = use_signal(|| false);
    let mut edit_open = use_signal(|| false);
    let mut tags_open = use_signal(|| false);
    let mut visibility_open = use_signal(|| false);
    let mut fav_open = use_signal(|| false);

    let Some(a) = found else {
        return rsx! {
            BackLink { label: "Back", fallback: Route::MyAvatars {} }
            EmptyState { text: "This avatar wasn't found." }
        };
    };

    let mut say = move |msg: String| toast.set(Some(tr!("toast-demo-action", action: msg)));

    let mut badges: Vec<String> = a.platforms.iter().map(|p| p.to_string()).collect();
    badges.push(if public() { "Public".into() } else { "Private".into() });
    badges.push(format!("Performance: {}", a.performance));

    let mut actions = vec![SheetAction::new("favorite", "Add to favorites"), SheetAction::new("fallback", "Set as fallback avatar")];
    if !a.mine {
        actions.push(SheetAction::danger("toggle-block", if blocked() { "Unblock avatar" } else { "Block avatar" }));
    }
    let fav_groups: Vec<SheetAction> = mock::favorite_groups()
        .into_iter()
        .filter(|g| g.kind == mock::FavKind::Avatars)
        .map(|g| SheetAction::new(g.id, g.name))
        .collect();

    rsx! {
        BackLink { label: "Back", fallback: Route::MyAvatars {} }
        EntityHeader {
            title: name(),
            initials: a.initials(),
            subtitle: "by {a.author} · v{a.version}",
            badges,
        }

        div { class: "btn-row",
            button {
                class: "btn primary",
                disabled: wearing() || blocked(),
                onclick: move |_| { wearing.set(true); say(tr!("toast-avatar-switched")); },
                if wearing() { "Wearing" } else { "Wear" }
            }
            button { class: "btn more", "aria-label": "More actions", onclick: move |_| more_open.set(true), "•••" }
        }

        TabStrip { items: vec![crate::i18n::tr!("tab-info"), crate::i18n::tr!("tab-gallery")], active: tab, fill: true }

        if tab() == 0 {
            if !description().is_empty() {
                p { class: "text-block section", "{description}" }
            }
            Section { title: "Details",
                if !a.author_id.is_empty() {
                    KeyValue { label: "Author", value: a.author, to: Route::UserDetail { id: a.author_id.to_string() } }
                }
                KeyValue { label: "Performance", value: a.performance }
                KeyValue { label: "Version", value: "{a.version}" }
                KeyValue { label: "Created", value: a.created }
                KeyValue { label: "Last updated", value: a.updated }
                KeyValue { label: "Time worn", value: a.time_spent }
            }
            Section { title: "Tags",
                TagChips { tags: a.tags.iter().map(|t| t.to_string()).collect::<Vec<_>>() }
            }
            div { class: "section fields",
                label { class: "field",
                    span { "Memo" }
                    textarea {
                        rows: "2",
                        placeholder: "Only you see this",
                        value: "{memo}",
                        oninput: move |e| memo.set(e.value()),
                    }
                }
            }
            if a.mine {
                Section { title: "Manage",
                    button { class: "row action", onclick: move |_| visibility_open.set(true),
                        span { class: "row-main", if public() { "Make private" } else { "Make public" } }
                    }
                    button { class: "row action", onclick: move |_| edit_open.set(true),
                        span { class: "row-main", "Edit name and description" }
                    }
                    button { class: "row action", onclick: move |_| say(tr!("toast-upload-unavailable")),
                        span { class: "row-main", "Change image" }
                    }
                    button { class: "row action", onclick: move |_| tags_open.set(true),
                        span { class: "row-main", "Content tags" }
                        span { class: "row-meta", "{content_tags.read().len()} set" }
                    }
                }
            }
        } else {
            EmptyState { text: "No gallery images.", hint: "Images the author adds show here." }
        }

        ActionSheet {
            open: more_open,
            title: name(),
            actions,
            onpick: move |action: SheetAction| match action.id.as_str() {
                "favorite" => fav_open.set(true),
                "toggle-block" => { blocked.toggle(); say(if blocked() { tr!("toast-blocked", name: name()) } else { tr!("toast-unblocked", name: name()) }); }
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
            open: visibility_open,
            title: if public() { "Make this avatar private?" } else { "Make this avatar public?" },
            message: if public() { "Only you will be able to wear it. Others wearing it keep it until they switch." } else { "Anyone who sees it can clone it if cloning is on." },
            confirm_label: if public() { "Make private" } else { "Make public" },
            onconfirm: move |_| { public.toggle(); say(tr!("toast-visibility-changed")); },
        }
        BottomSheet { open: edit_open, title: "Edit avatar",
            div { class: "fields",
                label { class: "field",
                    span { "Name" }
                    input { r#type: "text", value: "{name}", oninput: move |e| name.set(e.value()) }
                }
                label { class: "field",
                    span { "Description" }
                    textarea { rows: "3", value: "{description}", oninput: move |e| description.set(e.value()) }
                }
                button { class: "btn primary block", onclick: move |_| { edit_open.set(false); say(tr!("toast-saved")); }, "Save" }
            }
        }
        BottomSheet { open: tags_open, title: "Content tags",
            p { class: "hint sheet-text", "Mark what this avatar contains so people can filter it." }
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
        }
        Toast { msg: toast }
    }
}
