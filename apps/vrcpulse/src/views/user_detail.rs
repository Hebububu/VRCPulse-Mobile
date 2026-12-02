use dioxus::prelude::*;

use crate::components::{
    ActionSheet, BackLink, ConfirmSheet, EmptyState, EntityRow, Heatmap, InviteSheet, KeyValue,
    NoteMemoSheet, RemoteImage, Section, SheetAction, TabStrip, TagChips, Toast,
};
use crate::auth::use_auth;
use crate::i18n::{self, app_error_message, date_label, place_title, render, status_label, time_since, tr, trust_label};
use crate::live_friends::Detail;
use crate::mock::{self, Membership, Place, Relation};
use crate::people_state::use_people;
use crate::worlds_state::use_worlds;
use crate::Route;

const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];

/// Any user's profile: friends, people from search, group members, request senders.
/// Keyed by id so opening another user from this page starts with fresh state.
///
/// People the store knows (friends, and anyone fetched before) get the live profile.
/// Ids from screens that still run on mock data (search, groups, inbox, favorites)
/// keep the mock page: they never match a real VRChat id, so fetching them would only
/// end in "not found". On native builds every other id is fetched from VRChat.
#[component]
pub fn UserDetail(id: String) -> Element {
    let store = use_people();
    let known = store.state.read().people.contains_key(&id);
    let mock_only = mock::user(&id).is_some();
    if known || (!mock_only && !cfg!(target_arch = "wasm32")) {
        rsx! {
            LiveProfile { key: "{id}", id: id.clone() }
        }
    } else {
        rsx! {
            UserPage { key: "{id}", id: id.clone() }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum InviteMode {
    Invite,
    Request,
}

#[component]
fn UserPage(id: String) -> Element {
    let nav = use_navigator();
    let found = mock::user(&id);
    let profile = mock::profile(&id);

    let tab = use_signal(|| 0usize);
    let mut toast = use_signal(|| None::<String>);
    let note = use_signal(|| found.as_ref().map(|u| u.note.to_string()).unwrap_or_default());
    let memo = use_signal(|| profile.memo.to_string());
    let mut relation = use_signal(|| mock::relation(&id));
    let mut favorite = use_signal(|| found.as_ref().is_some_and(|u| u.favorite));
    let mut muted = use_signal(|| false);
    let mut blocked = use_signal(|| false);
    let mut avatar_hidden = use_signal(|| false);
    let mut interaction_off = use_signal(|| false);
    let mut chatbox_off = use_signal(|| false);
    let mut more_open = use_signal(|| false);
    let mut memo_open = use_signal(|| false);
    let mut invite_open = use_signal(|| false);
    let mut invite_mode = use_signal(|| InviteMode::Invite);
    let mut group_pick_open = use_signal(|| false);
    let mut unfriend_open = use_signal(|| false);
    let period = use_signal(|| 0usize);

    let Some(user) = found else {
        return rsx! {
            BackLink { label: "Back", fallback: Route::Friends {} }
            EmptyState { text: "This user wasn't found." }
        };
    };

    let name = user.name;
    let avatar_id = profile.avatar_id;
    let in_instance = matches!(user.place, Place::Instance { .. });
    let mut say = move |msg: String| toast.set(Some(tr!("toast-demo-action", action: msg)));
    let rel = relation();

    // "…" menu, mirroring VRCX's user dialog actions that make sense on a phone.
    let mut actions = vec![SheetAction::new("edit-note", "Edit note and memo")];
    if rel == Relation::Friend {
        actions.push(SheetAction::new("toggle-favorite", if favorite() { "Remove from favorites" } else { "Add to favorites" }));
        actions.push(SheetAction::new("boop", "Send boop"));
    }
    actions.push(SheetAction::new("group-invite", "Invite to group"));
    actions.push(SheetAction::new("previous-instances", "Show previous instances"));
    actions.push(SheetAction::new("avatar-author", "Show avatar author"));
    actions.push(SheetAction::new("toggle-avatar", if avatar_hidden() { "Show avatar" } else { "Hide avatar" }));
    actions.push(SheetAction::new("toggle-interaction", if interaction_off() { "Allow avatar interaction" } else { "Block avatar interaction" }));
    actions.push(SheetAction::new("toggle-chatbox", if chatbox_off() { "Show chatbox" } else { "Hide chatbox" }));
    actions.push(SheetAction::new("toggle-mute", if muted() { "Unmute" } else { "Mute" }));
    actions.push(SheetAction::danger("toggle-block", if blocked() { "Unblock" } else { "Block" }));
    actions.push(SheetAction::danger("report", "Report user"));
    if rel == Relation::Friend {
        actions.push(SheetAction::danger("unfriend", "Unfriend"));
    }

    let on_action = move |action: SheetAction| match action.id.as_str() {
        "edit-note" => memo_open.set(true),
        "toggle-favorite" => {
            favorite.toggle();
            say(if favorite() {
                tr!("toast-favorite-added", name: name)
            } else {
                tr!("toast-favorite-removed", name: name)
            });
        }
        "boop" => say(tr!("toast-booped", name: name)),
        "group-invite" => group_pick_open.set(true),
        "previous-instances" | "report" => say(tr!("toast-demo-preview")),
        "avatar-author" => match mock::avatar(avatar_id) {
            Some(a) if !a.author_id.is_empty() => {
                nav.push(Route::UserDetail { id: a.author_id.to_string() });
            }
            _ => toast.set(Some(tr!("profile-demo-avatar-yours"))),
        },
        "toggle-avatar" => {
            avatar_hidden.toggle();
            say(if avatar_hidden() { tr!("toast-avatar-hidden") } else { tr!("toast-avatar-shown") });
        }
        "toggle-interaction" => {
            interaction_off.toggle();
            say(if interaction_off() { tr!("toast-interaction-disabled") } else { tr!("toast-interaction-enabled") });
        }
        "toggle-chatbox" => {
            chatbox_off.toggle();
            say(if chatbox_off() { tr!("toast-chatbox-hidden") } else { tr!("toast-chatbox-shown") });
        }
        "toggle-mute" => {
            muted.toggle();
            say(if muted() { tr!("toast-muted", name: name) } else { tr!("toast-unmuted", name: name) });
        }
        "toggle-block" => {
            blocked.toggle();
            say(if blocked() { tr!("toast-blocked", name: name) } else { tr!("toast-unblocked", name: name) });
        }
        "unfriend" => unfriend_open.set(true),
        _ => {}
    };

    let my_groups: Vec<SheetAction> = mock::groups()
        .into_iter()
        .filter(|g| matches!(g.membership, Membership::Owner | Membership::Member))
        .map(|g| SheetAction::new(g.id, g.name))
        .collect();

    let mut badges = vec![user.trust.label().to_string(), user.platform.to_string()];
    if favorite() {
        badges.push("Favorite".into());
    }

    rsx! {
        BackLink { label: "Back", fallback: Route::Friends {} }

        div { class: "profile-head",
            RemoteImage { initials: user.initials(), status: user.status, large: true }
            h1 { "{name}" }
            p { class: "profile-meta",
                span { class: "status-dot inline {user.status.class()}" }
                "{user.status.label()}"
                if !profile.pronouns.is_empty() {
                    " · {profile.pronouns}"
                }
            }
            if !user.status_desc.is_empty() {
                p { class: "profile-quote", "{user.status_desc}" }
            }
            TagChips { tags: badges }
        }

        div { class: "btn-row",
            {match rel {
                Relation::Friend => rsx! {
                    button {
                        class: "btn primary",
                        onclick: move |_| { invite_mode.set(InviteMode::Invite); invite_open.set(true); },
                        "Invite"
                    }
                    button {
                        class: "btn",
                        disabled: !in_instance,
                        onclick: move |_| { invite_mode.set(InviteMode::Request); invite_open.set(true); },
                        "Request invite"
                    }
                },
                Relation::Incoming => rsx! {
                    button {
                        class: "btn primary",
                        onclick: move |_| { relation.set(Relation::Friend); say(tr!("toast-now-friends", name: name)); },
                        "Accept request"
                    }
                    button {
                        class: "btn",
                        onclick: move |_| { relation.set(Relation::None); say(tr!("toast-declined")); },
                        "Decline"
                    }
                },
                Relation::Outgoing => rsx! {
                    button {
                        class: "btn",
                        onclick: move |_| { relation.set(Relation::None); say(tr!("toast-request-canceled")); },
                        "Cancel friend request"
                    }
                },
                Relation::None => rsx! {
                    button {
                        class: "btn primary",
                        onclick: move |_| { relation.set(Relation::Outgoing); say(tr!("toast-friend-request-sent", name: name)); },
                        "Send friend request"
                    }
                },
            }}
            button {
                class: "btn more",
                "aria-label": "More actions",
                onclick: move |_| more_open.set(true),
                "•••"
            }
        }

        TabStrip {
            items: vec![tr!("tab-info"), tr!("tab-groups"), tr!("tab-worlds"), tr!("tab-avatars"), tr!("tab-activity")],
            active: tab,
        }

        {match tab() {
            0 => rsx! {
                InfoTab { user_id: id.clone(), note: note(), memo: memo(), onedit: move |_| memo_open.set(true) }
            },
            1 => rsx! {
                if profile.groups.is_empty() {
                    EmptyState { text: "No public groups." }
                }
                div { class: "list",
                    for g in profile.groups.iter().filter_map(|g| mock::group(g)) {
                        EntityRow {
                            key: "{g.id}",
                            to: Route::GroupDetail { id: g.id.to_string() },
                            title: g.name,
                            initials: g.initials(),
                            subtitle: "{g.members} members",
                            meta: if profile.represented_group == Some(g.id) { "Represented" } else { "" },
                        }
                    }
                }
            },
            2 => rsx! {
                if profile.worlds.is_empty() {
                    EmptyState { text: "No public worlds." }
                }
                div { class: "list",
                    for w in profile.worlds.iter().filter_map(|w| mock::world(w)) {
                        EntityRow {
                            key: "{w.id}",
                            to: Route::WorldDetail { id: w.id.to_string() },
                            title: w.name,
                            initials: w.initials(),
                            subtitle: "{w.visits} visits · {w.favorites} favorites",
                        }
                    }
                }
            },
            3 => rsx! {
                if profile.avatars.is_empty() {
                    EmptyState { text: "No public avatars." }
                }
                div { class: "list",
                    for a in profile.avatars.iter().filter_map(|a| mock::avatar(a)) {
                        EntityRow {
                            key: "{a.id}",
                            to: Route::AvatarDetail { id: a.id.to_string() },
                            title: a.name,
                            initials: a.initials(),
                            subtitle: a.platforms.join(" · "),
                            meta: if a.public { "Public" } else { "Private" },
                        }
                    }
                }
            },
            _ => rsx! {
                ActivityTab { user_id: id.clone(), period }
            },
        }}

        ActionSheet { open: more_open, title: "{name}", actions, onpick: on_action }
        ActionSheet {
            open: group_pick_open,
            title: "Invite {name} to a group",
            actions: my_groups,
            onpick: move |g: SheetAction| say(tr!("toast-invited-to-group", name: name, group: g.label)),
        }
        NoteMemoSheet {
            open: memo_open,
            name: name,
            note,
            memo,
            onsave: move |_| toast.set(Some(tr!("profile-demo-memo-saved"))),
        }
        InviteSheet {
            open: invite_open,
            title: if invite_mode() == InviteMode::Invite { format!("Invite {name} to your instance") } else { format!("Ask {name} for an invite") },
            action_label: if invite_mode() == InviteMode::Invite { "Send invite" } else { "Send request" },
            onsend: move |msg: String| {
                let action = if invite_mode() == InviteMode::Invite { tr!("toast-invited", name: name) } else { tr!("toast-invite-requested", name: name) };
                say(if msg.is_empty() { action } else { tr!("toast-with-message", action: action, message: msg) });
            },
        }
        ConfirmSheet {
            open: unfriend_open,
            title: "Unfriend {name}?",
            message: "You'll stop seeing where they are. You can send a new friend request later.",
            confirm_label: "Unfriend",
            danger: true,
            onconfirm: move |_| {
                relation.set(Relation::None);
                say(tr!("toast-unfriended", name: name));
            },
        }
        Toast { msg: toast }
    }
}

/// Info tab: location, note and memo, avatar, group, home, bio, history, activity summary.
#[component]
fn InfoTab(user_id: String, note: String, memo: String, onedit: EventHandler<()>) -> Element {
    let Some(user) = mock::user(&user_id) else {
        return rsx! {};
    };
    let p = mock::profile(&user_id);
    let is_friend = mock::relation(&user_id) == Relation::Friend;
    let avatar = mock::avatar(p.avatar_id);
    let group = p.represented_group.and_then(mock::group);
    let home = mock::world(p.home_world);
    let links: Vec<String> = p.bio_links.iter().map(|s| s.to_string()).collect();

    rsx! {
        if is_friend {
            Section { title: "Location",
                KeyValue { label: "Now", value: user.place.label() }
            }
        }

        Section { title: "Note and memo", note: "Tap to edit",
            button { class: "row action", onclick: move |_| onedit.call(()),
                div { class: "row-main",
                    div { class: "row-sub", "Note" }
                    div { class: if note.is_empty() { "row-title muted" } else { "row-title" },
                        if note.is_empty() { "No note" } else { "{note}" }
                    }
                }
            }
            button { class: "row action", onclick: move |_| onedit.call(()),
                div { class: "row-main",
                    div { class: "row-sub", "Memo · this phone only" }
                    div { class: if memo.is_empty() { "row-title muted" } else { "row-title" },
                        if memo.is_empty() { "No memo" } else { "{memo}" }
                    }
                }
            }
        }

        Section { title: "Profile",
            if let Some(a) = avatar {
                KeyValue { label: "Avatar", value: a.name, to: Route::AvatarDetail { id: a.id.to_string() } }
            }
            KeyValue { label: "Avatar cloning", value: if p.avatar_cloning { "On" } else { "Off" } }
            if let Some(g) = group {
                KeyValue { label: "Represents", value: g.name, to: Route::GroupDetail { id: g.id.to_string() } }
            }
            if let Some(w) = home {
                KeyValue { label: "Home", value: w.name, to: Route::WorldDetail { id: w.id.to_string() } }
            }
        }

        if !user.bio.is_empty() || !links.is_empty() {
            Section { title: "Bio",
                if !user.bio.is_empty() {
                    p { class: "text-block", "{user.bio}" }
                }
                TagChips { tags: links }
            }
        }

        if !p.relationship.is_empty() {
            Section { title: "Relationship history",
                for (i, line) in p.relationship.iter().enumerate() {
                    div { key: "{i}", class: "row static", span { class: "row-main", "{line}" } }
                }
            }
        }

        Section { title: "Activity summary",
            KeyValue { label: "Last seen", value: user.last_seen }
            KeyValue { label: "Last activity", value: p.last_activity }
            KeyValue { label: "Play time", value: p.play_time }
            if is_friend {
                KeyValue { label: "Times joined together", value: "{p.join_count}" }
                KeyValue { label: "Time together", value: p.time_together }
            }
        }
    }
}

/// Activity tab: weekday × hour heatmap and the busiest day and hour.
#[component]
fn ActivityTab(user_id: String, period: Signal<usize>) -> Element {
    let grid = mock::activity(&user_id);
    let day_totals: Vec<u32> = grid.iter().map(|r| r.iter().map(|v| *v as u32).sum()).collect();
    let busiest_day = day_totals.iter().enumerate().max_by_key(|(_, v)| **v).map(|(i, _)| i).unwrap_or(0);
    let busiest_hour = (0..24)
        .max_by_key(|h| grid.iter().map(|r| r[*h] as u32).sum::<u32>())
        .unwrap_or(0);
    let total: u32 = day_totals.iter().sum();

    rsx! {
        TabStrip { items: vec![tr!("tab-days", n: 30), tr!("tab-days", n: 90), tr!("tab-all")], active: period, fill: true }
        if total == 0 {
            EmptyState { text: "No activity recorded yet.", hint: "VRCPulse records activity while it's collecting." }
        } else {
            Section { title: "When they're online",
                Heatmap { grid }
            }
            Section { title: "Summary",
                KeyValue { label: "Most active day", value: DAYS[busiest_day] }
                KeyValue { label: "Most active time", value: format!("{busiest_hour:02}:00 – {:02}:00", (busiest_hour + 1) % 24) }
            }
            p { class: "hint", "Based on what VRCPulse saw while collecting. Gaps aren't counted." }
        }
    }
}

/// A live person's profile (friends and anyone fetched through `GET users/{id}`). Opens
/// at once from what the store already has; the full profile fills in when loaded.
#[component]
fn LiveProfile(id: String) -> Element {
    let auth = use_auth();
    let store = use_people();
    let worlds = use_worlds();
    {
        let id = id.clone();
        use_hook(move || store.open_profile(auth, id));
    }

    let state = store.state.read();
    let back = rsx! {
        BackLink { label: tr!("profile-back"), fallback: Route::Friends {} }
    };
    let Some(person) = state.people.get(&id).cloned() else {
        let missing = state.missing.contains(&id);
        drop(state);
        return rsx! {
            {back}
            if missing {
                EmptyState { text: tr!("profile-not-found") }
            } else {
                div { class: "loading-block", role: "status", "aria-label": tr!("profile-loading"),
                    span { class: "spinner lg" }
                }
            }
        };
    };
    drop(state);

    let now = i18n::now();
    let mut chips = vec![render(&trust_label(person.trust))];
    if !person.platform.is_empty() {
        chips.push(person.platform.clone());
    }
    let world = person.place.world_id().and_then(|w| worlds.get(w));
    let location = place_title(&person.place, world.as_ref());
    let links = person.bio_links.clone();
    let profile = match &person.detail {
        Detail::Ready { profile, .. } => Some(profile.clone()),
        _ => None,
    };
    let badges: Vec<String> = profile.as_ref().map(|p| p.badges.iter().map(|b| b.name.clone()).filter(|n| !n.is_empty()).collect()).unwrap_or_default();

    rsx! {
        {back}

        div { class: "profile-head",
            RemoteImage { url: person.thumb_url.clone(), initials: person.initials(), status: person.status, large: true }
            h1 { "{person.display_name}" }
            p { class: "profile-meta",
                span { class: "status-dot inline {person.status.class()}" }
                {render(&status_label(person.status))}
                if !person.pronouns.is_empty() {
                    " · {person.pronouns}"
                }
            }
            if !person.status_description.is_empty() {
                p { class: "profile-quote", "{person.status_description}" }
            }
            TagChips { tags: chips }
        }

        Section { title: tr!("profile-section-profile"),
            if !location.is_empty() {
                KeyValue { label: tr!("profile-location"), value: location }
            }
            KeyValue { label: tr!("profile-trust"), value: render(&trust_label(person.trust)) }
            if !person.platform.is_empty() {
                KeyValue { label: tr!("profile-platform"), value: person.platform.clone() }
            }
            if let Some(t) = person.last_login {
                KeyValue { label: tr!("profile-last-login"), value: render(&time_since(t, now)) }
            }
            if let Some(t) = profile.as_ref().and_then(|p| p.last_activity) {
                KeyValue { label: tr!("profile-last-activity"), value: render(&time_since(t, now)) }
            }
            if let Some(t) = profile.as_ref().and_then(|p| p.date_joined) {
                KeyValue { label: tr!("profile-joined"), value: render(&date_label(t)) }
            }
            {match &person.detail {
                Detail::Loading | Detail::NotLoaded => rsx! {
                    div { class: "row", role: "status", "aria-label": tr!("profile-loading"),
                        span { class: "spinner" }
                    }
                },
                Detail::Failed(e) => {
                    let id = id.clone();
                    rsx! {
                        div { class: "notice inline-error", role: "alert",
                            span { {format!("{} {}", tr!("profile-details-failed"), render(&app_error_message(e)))} }
                            button { class: "btn small", onclick: move |_| store.open_profile(auth, id.clone()), {tr!("friends-retry")} }
                        }
                    }
                }
                Detail::Ready { .. } => rsx! {},
            }}
        }

        if !badges.is_empty() {
            Section { title: tr!("profile-badges"),
                TagChips { tags: badges }
            }
        }

        if !person.bio.is_empty() || !links.is_empty() {
            Section { title: tr!("profile-section-bio"),
                if !person.bio.is_empty() {
                    p { class: "text-block", "{person.bio}" }
                }
                TagChips { tags: links }
            }
        }
    }
}
