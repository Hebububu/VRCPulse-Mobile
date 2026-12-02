//! My groups (memberships, invites, requests, blocks) and the group detail page.

use dioxus::prelude::*;
use crate::i18n::tr;

use crate::components::{
    ActionSheet, BackLink, BottomSheet, CheckRow, ConfirmSheet, EmptyState, EntityHeader, EntityRow, FriendRow,
    KeyValue, SearchBar, Section, SheetAction, TabStrip, Thumb, ToggleRow, Toast,
};
use crate::mock::{self, GroupInfo, Membership};
use crate::Route;

/// Your groups in sections: ones you own, joined, invites, pending requests, blocked.
#[component]
pub fn MyGroups() -> Element {
    let query = use_signal(String::new);
    let mut groups = use_signal(mock::groups);
    let mut toast = use_signal(|| None::<String>);

    let q = query.read().trim().to_lowercase();
    let visible: Vec<GroupInfo> = groups()
        .into_iter()
        .filter(|g| q.is_empty() || g.name.to_lowercase().contains(&q) || g.short_code.to_lowercase().contains(&q))
        .collect();
    let of = |m: Membership| visible.iter().filter(|g| g.membership == m).cloned().collect::<Vec<_>>();
    let (own, joined, invited, pending, blocked) =
        (of(Membership::Owner), of(Membership::Member), of(Membership::Invited), of(Membership::Pending), of(Membership::Blocked));

    let mut set_membership = move |id: &'static str, m: Membership, msg: String| {
        if let Some(g) = groups.write().iter_mut().find(|g| g.id == id) {
            g.membership = m;
        }
        toast.set(Some(tr!("toast-demo-action", action: msg)));
    };

    rsx! {
        BackLink { label: "Me", fallback: Route::Me {} }
        header { class: "page-header",
            h1 { "Groups" }
            span { class: "page-note", "{own.len() + joined.len()} joined" }
        }
        SearchBar { value: query, placeholder: "Search your groups" }

        if !invited.is_empty() {
            Section { title: "Invites",
                for g in invited {
                    div { key: "{g.id}", class: "row static",
                        Thumb { label: g.initials() }
                        Link { class: "row-main", to: Route::GroupDetail { id: g.id.to_string() },
                            div { class: "row-title", "{g.name}" }
                            div { class: "row-sub", "{g.members} members" }
                        }
                        button { class: "btn small primary", onclick: move |_| set_membership(g.id, Membership::Member, tr!("toast-joined", name: g.name)), "Accept" }
                        button { class: "btn small", onclick: move |_| set_membership(g.id, Membership::None, tr!("toast-declined")), "Decline" }
                    }
                }
            }
        }
        if !own.is_empty() {
            Section { title: "Yours",
                for g in own {
                    GroupRow { key: "{g.id}", group: g }
                }
            }
        }
        Section { title: "Joined",
            if joined.is_empty() {
                EmptyState { text: "You haven't joined any groups." }
            }
            for g in joined {
                GroupRow { key: "{g.id}", group: g }
            }
        }
        if !pending.is_empty() {
            Section { title: "Waiting for approval",
                for g in pending {
                    div { key: "{g.id}", class: "row static",
                        Thumb { label: g.initials() }
                        Link { class: "row-main", to: Route::GroupDetail { id: g.id.to_string() },
                            div { class: "row-title", "{g.name}" }
                            div { class: "row-sub", "Request sent" }
                        }
                        button { class: "btn small", onclick: move |_| set_membership(g.id, Membership::None, tr!("toast-request-canceled")), "Cancel" }
                    }
                }
            }
        }
        if !blocked.is_empty() {
            Section { title: "Blocked",
                for g in blocked {
                    div { key: "{g.id}", class: "row static",
                        Thumb { label: g.initials() }
                        div { class: "row-main", div { class: "row-title", "{g.name}" } }
                        button { class: "btn small", onclick: move |_| set_membership(g.id, Membership::None, tr!("toast-unblocked", name: g.name)), "Unblock" }
                    }
                }
            }
        }
        Toast { msg: toast }
    }
}

#[component]
fn GroupRow(group: GroupInfo) -> Element {
    rsx! {
        EntityRow {
            to: Route::GroupDetail { id: group.id.to_string() },
            title: group.name,
            initials: group.initials(),
            subtitle: "{group.short_code} · {group.members} members",
            meta: if group.visible { group.role.to_string() } else { format!("{} · hidden", group.role) },
        }
    }
}

/// One group: overview, posts, events, members, instances, photos, and actions that
/// depend on your membership.
#[component]
pub fn GroupDetail(id: String) -> Element {
    rsx! {
        GroupPage { key: "{id}", id: id.clone() }
    }
}

#[component]
fn GroupPage(id: String) -> Element {
    let found = mock::group(&id);
    let tab = use_signal(|| 0usize);
    let mut toast = use_signal(|| None::<String>);
    let mut membership = use_signal(|| found.as_ref().map(|g| g.membership).unwrap_or(Membership::None));
    let visible = use_signal(|| found.as_ref().is_some_and(|g| g.visible));
    // (title, body, date)
    let mut posts = use_signal(|| {
        found
            .as_ref()
            .map(|g| g.posts.iter().map(|p| (p.title.to_string(), p.body.to_string(), p.date.to_string())).collect::<Vec<_>>())
            .unwrap_or_default()
    });
    let mut events = use_signal(|| {
        found
            .as_ref()
            .map(|g| g.events.iter().map(|(t, w)| (t.to_string(), w.to_string())).collect::<Vec<_>>())
            .unwrap_or_default()
    });
    let mut more_open = use_signal(|| false);
    let mut leave_open = use_signal(|| false);
    let mut post_open = use_signal(|| false);
    let mut event_open = use_signal(|| false);
    let mut invite_open = use_signal(|| false);
    let mut edit_open = use_signal(|| false);
    let mut post_title = use_signal(String::new);
    let mut post_body = use_signal(String::new);
    let notify = use_signal(|| true);
    let mut event_title = use_signal(String::new);
    let mut event_when = use_signal(String::new);
    let mut invitees = use_signal(Vec::<&'static str>::new);
    let mut description = use_signal(|| found.as_ref().map(|g| g.description.to_string()).unwrap_or_default());
    let mut rules = use_signal(|| found.as_ref().map(|g| g.rules.to_string()).unwrap_or_default());

    let Some(g) = found else {
        return rsx! {
            BackLink { label: "Back", fallback: Route::MyGroups {} }
            EmptyState { text: "This group wasn't found." }
        };
    };

    let gname = g.name;
    let mut say = move |msg: String| toast.set(Some(tr!("toast-demo-action", action: msg)));
    let m = membership();
    let is_owner = m == Membership::Owner;
    let is_member = matches!(m, Membership::Owner | Membership::Member);

    let mut badges: Vec<String> = g.tags.iter().map(|t| t.to_string()).collect();
    if is_member && !g.role.is_empty() {
        badges.push(g.role.to_string());
    }

    let mut actions = vec![SheetAction::new("share", "Share link")];
    if is_member {
        actions.push(SheetAction::new("invite", "Invite friends"));
        actions.push(SheetAction::new("toggle-visible", if visible() { "Hide from my profile" } else { "Show on my profile" }));
    }
    if is_owner {
        actions.push(SheetAction::new("edit", "Edit group profile"));
        actions.push(SheetAction::new("media", "Change icon or banner"));
    }
    if m == Membership::Member {
        actions.push(SheetAction::danger("leave", "Leave group"));
    }
    if !is_member && m != Membership::Blocked {
        actions.push(SheetAction::danger("block", "Block group"));
    }

    let friends: Vec<_> = mock::friends().into_iter().filter(|f| !g.member_ids.contains(&f.id)).collect();
    let members: Vec<_> = g.member_ids.iter().filter_map(|id| mock::user(id)).collect();

    rsx! {
        BackLink { label: "Back", fallback: Route::MyGroups {} }
        EntityHeader {
            title: gname,
            initials: g.initials(),
            subtitle: "{g.short_code} · {g.members} members",
            badges,
            banner: true,
        }

        div { class: "btn-row",
            {match m {
                Membership::Owner => rsx! {
                    button { class: "btn primary", onclick: move |_| post_open.set(true), "New post" }
                    button { class: "btn", onclick: move |_| event_open.set(true), "New event" }
                },
                Membership::Member => rsx! {
                    button { class: "btn primary", onclick: move |_| invite_open.set(true), "Invite friends" }
                },
                Membership::Invited => rsx! {
                    button { class: "btn primary", onclick: move |_| { membership.set(Membership::Member); say(tr!("toast-joined", name: gname)); }, "Accept invite" }
                    button { class: "btn", onclick: move |_| { membership.set(Membership::None); say(tr!("toast-declined")); }, "Decline" }
                },
                Membership::Pending => rsx! {
                    button { class: "btn", onclick: move |_| { membership.set(Membership::None); say(tr!("toast-request-canceled")); }, "Cancel join request" }
                },
                Membership::Blocked => rsx! {
                    button { class: "btn", onclick: move |_| { membership.set(Membership::None); say(tr!("toast-unblocked", name: gname)); }, "Unblock" }
                },
                Membership::None => rsx! {
                    button { class: "btn primary", onclick: move |_| { membership.set(Membership::Pending); say(tr!("toast-request-sent")); }, "Join group" }
                },
            }}
            button { class: "btn more", "aria-label": "More actions", onclick: move |_| more_open.set(true), "•••" }
        }

        TabStrip {
            items: vec![
                crate::i18n::tr!("tab-overview"), crate::i18n::tr!("tab-posts"), crate::i18n::tr!("tab-events"),
                crate::i18n::tr!("tab-members"), crate::i18n::tr!("tab-instances"), crate::i18n::tr!("tab-photos"),
            ],
            active: tab,
        }

        {match tab() {
            0 => rsx! {
                if !description().is_empty() {
                    p { class: "text-block section", "{description}" }
                }
                Section { title: "Details",
                    KeyValue { label: "Owner", value: g.owner }
                    KeyValue { label: "Members", value: "{g.members}" }
                    KeyValue { label: "Code", value: g.short_code }
                    if is_member {
                        KeyValue { label: "On your profile", value: if visible() { "Shown" } else { "Hidden" } }
                    }
                }
                if !rules().is_empty() {
                    Section { title: "Rules",
                        p { class: "text-block", "{rules}" }
                    }
                }
            },
            1 => rsx! {
                if is_owner {
                    button { class: "btn block section", onclick: move |_| post_open.set(true), "New post" }
                }
                if posts.read().is_empty() {
                    EmptyState { text: "No posts yet." }
                }
                div { class: "list",
                    for (i, (title, body, date)) in posts().into_iter().enumerate() {
                        div { key: "{i}", class: "row static post",
                            div { class: "row-main",
                                div { class: "row-title", "{title}" }
                                div { class: "row-sub wrap", "{body}" }
                            }
                            span { class: "row-meta", "{date}" }
                        }
                    }
                }
            },
            2 => rsx! {
                if is_owner {
                    button { class: "btn block section", onclick: move |_| event_open.set(true), "New event" }
                }
                if events.read().is_empty() {
                    EmptyState { text: "No upcoming events." }
                }
                div { class: "list",
                    for (i, (title, when)) in events().into_iter().enumerate() {
                        div { key: "{i}", class: "row static",
                            span { class: "row-main row-title", "{title}" }
                            span { class: "row-meta", "{when}" }
                        }
                    }
                }
            },
            3 => rsx! {
                p { class: "hint section", "Showing members you know. VRChat lists the rest in pages." }
                div { class: "list",
                    for f in members {
                        FriendRow { key: "{f.id}", friend: f }
                    }
                }
            },
            4 => rsx! {
                if g.instances.is_empty() {
                    EmptyState { text: "No open group instances." }
                }
                div { class: "list",
                    for (wid, access, users) in g.instances.iter().copied() {
                        if let Some(w) = mock::world(wid) {
                            EntityRow {
                                key: "{wid}",
                                to: Route::WorldDetail { id: wid.to_string() },
                                title: w.name,
                                initials: w.initials(),
                                subtitle: access,
                                meta: "{users} people",
                            }
                        }
                    }
                }
            },
            _ => rsx! {
                if g.photos == 0 {
                    EmptyState { text: "No photos yet." }
                } else {
                    div { class: "media-grid",
                        for i in 0..g.photos.min(9) {
                            Thumb { key: "{i}", label: "{i + 1}", class: "fill".to_string() }
                        }
                    }
                    p { class: "hint", "{g.photos} photos in this group's gallery." }
                }
            },
        }}

        ActionSheet {
            open: more_open,
            title: gname,
            actions,
            onpick: move |action: SheetAction| match action.id.as_str() {
                "invite" => invite_open.set(true),
                "toggle-visible" => {
                    let mut v = visible;
                    v.toggle();
                    say(if v() { tr!("toast-group-shown") } else { tr!("toast-group-hidden") });
                }
                "edit" => edit_open.set(true),
                "leave" => leave_open.set(true),
                "block" => { membership.set(Membership::Blocked); say(tr!("toast-blocked", name: gname)); }
                _ => say(tr!("toast-demo-preview")),
            },
        }
        ConfirmSheet {
            open: leave_open,
            title: "Leave {gname}?",
            message: "You'll need a new invite or approval to rejoin.",
            confirm_label: "Leave",
            danger: true,
            onconfirm: move |_| { membership.set(Membership::None); say(tr!("toast-group-left", name: gname)); },
        }
        BottomSheet { open: invite_open, title: "Invite friends to {gname}",
            div { class: "list",
                for f in friends {
                    CheckRow {
                        key: "{f.id}",
                        label: f.name,
                        sub: f.trust.label(),
                        checked: invitees.read().contains(&f.id),
                        ontoggle: move |_| {
                            let mut list = invitees.write();
                            match list.iter().position(|x| *x == f.id) {
                                Some(i) => { list.remove(i); }
                                None => list.push(f.id),
                            }
                        },
                    }
                }
            }
            button {
                class: "btn primary block",
                disabled: invitees.read().is_empty(),
                onclick: move |_| {
                    let n = invitees.read().len();
                    invitees.write().clear();
                    invite_open.set(false);
                    say(tr!("toast-group-invites", n: n, name: gname));
                },
                "Send invites"
            }
        }
        BottomSheet { open: post_open, title: "New post",
            div { class: "fields",
                label { class: "field",
                    span { "Title" }
                    input { r#type: "text", value: "{post_title}", oninput: move |e| post_title.set(e.value()) }
                }
                label { class: "field",
                    span { "Text" }
                    textarea { rows: "4", value: "{post_body}", oninput: move |e| post_body.set(e.value()) }
                }
            }
            div { class: "list", ToggleRow { label: "Notify members", value: notify } }
            button {
                class: "btn primary block",
                disabled: post_title.read().trim().is_empty(),
                onclick: move |_| {
                    posts.write().insert(0, (post_title(), post_body(), "Now".to_string()));
                    post_title.set(String::new());
                    post_body.set(String::new());
                    post_open.set(false);
                    say(tr!("toast-posted"));
                },
                "Post"
            }
        }
        BottomSheet { open: event_open, title: "New event",
            div { class: "fields",
                label { class: "field",
                    span { "Title" }
                    input { r#type: "text", value: "{event_title}", oninput: move |e| event_title.set(e.value()) }
                }
                label { class: "field",
                    span { "Starts" }
                    input { r#type: "datetime-local", value: "{event_when}", oninput: move |e| event_when.set(e.value()) }
                }
            }
            button {
                class: "btn primary block",
                disabled: event_title.read().trim().is_empty() || event_when.read().is_empty(),
                onclick: move |_| {
                    events.write().insert(0, (event_title(), event_when().replace('T', " ")));
                    event_title.set(String::new());
                    event_when.set(String::new());
                    event_open.set(false);
                    say(tr!("toast-event-created"));
                },
                "Create event"
            }
        }
        BottomSheet { open: edit_open, title: "Edit group profile",
            div { class: "fields",
                label { class: "field",
                    span { "Description" }
                    textarea { rows: "3", value: "{description}", oninput: move |e| description.set(e.value()) }
                }
                label { class: "field",
                    span { "Rules" }
                    textarea { rows: "3", value: "{rules}", oninput: move |e| rules.set(e.value()) }
                }
                button { class: "btn primary block", onclick: move |_| { edit_open.set(false); say(tr!("toast-saved")); }, "Save" }
            }
        }
        Toast { msg: toast }
    }
}
