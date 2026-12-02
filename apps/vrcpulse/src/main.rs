use dioxus::prelude::*;

mod auth;
mod components;
mod i18n;
mod live_friends;
mod me_state;
mod mock;
mod people_state;
mod preferences;
mod theme;
mod views;
mod worlds_state;

use components::TabLayout;
use views::{
    AlertRules, AvatarDetail, EditProfile, Favorites, Feed, Friends, GroupDetail, Inbox, Login, Me, Moderation,
    MyAvatars, MyGroups, MyWorlds, NotFound, ProfileMedia, Search, Settings, UserDetail, WorldDetail,
};

#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
enum Route {
    #[route("/")]
    Login {},
    #[layout(TabLayout)]
        // Friends tab
        #[route("/friends")]
        Friends {},
        #[route("/search")]
        Search {},
        #[route("/users/:id")]
        UserDetail { id: String },
        // Feed tab
        #[route("/feed")]
        Feed {},
        // Alerts tab: inbox, then the rules for push alerts
        #[route("/alerts")]
        Inbox {},
        #[route("/alerts/rules")]
        AlertRules {},
        // Me tab
        #[route("/me")]
        Me {},
        #[route("/me/edit")]
        EditProfile {},
        #[route("/me/media")]
        ProfileMedia {},
        #[route("/me/avatars")]
        MyAvatars {},
        #[route("/me/worlds")]
        MyWorlds {},
        #[route("/me/groups")]
        MyGroups {},
        #[route("/me/favorites")]
        Favorites {},
        #[route("/me/moderation")]
        Moderation {},
        #[route("/me/settings")]
        Settings {},
        // Opened from any tab
        #[route("/avatars/:id")]
        AvatarDetail { id: String },
        #[route("/worlds/:id")]
        WorldDetail { id: String },
        #[route("/groups/:id")]
        GroupDetail { id: String },
    #[end_layout]
    #[route("/:..segments")]
    NotFound { segments: Vec<String> },
}

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/main.css");

fn main() {
    // On desktop, open a phone-sized window so the layout matches a mobile screen.
    #[cfg(feature = "desktop")]
    {
        use dioxus::desktop::{Config, LogicalSize, WindowBuilder};
        let window = WindowBuilder::new()
            .with_title("VRCPulse")
            .with_inner_size(LogicalSize::new(400.0, 820.0));
        dioxus::LaunchBuilder::desktop()
            .with_cfg(Config::new().with_window(window))
            .launch(App);
    }

    #[cfg(not(feature = "desktop"))]
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    theme::use_theme_provider();
    i18n::use_i18n_provider();
    me_state::use_me_provider();
    auth::use_auth_provider();
    components::use_image_provider();
    let worlds = worlds_state::use_worlds_provider();
    people_state::use_people_provider(worlds);

    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: MAIN_CSS }
        document::Meta {
            name: "viewport",
            content: "width=device-width, initial-scale=1, viewport-fit=cover",
        }
        document::Meta { name: "color-scheme", content: "light dark" }
        Router::<Route> {}
    }
}
