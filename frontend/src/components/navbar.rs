//! Navigation bar component

use leptos::*;
use leptos_router::*;

use crate::api;
use crate::models::User;
use crate::AuthContext;

/// Main navigation bar with user info and logout
#[component]
pub fn Navbar(
    user: Signal<Option<User>>,
) -> impl IntoView {
    let auth = expect_context::<AuthContext>();
    let navigate = use_navigate();
    
    let handle_logout = move |_: ev::MouseEvent| {
        api::logout();
        auth.set_user.set(None);
        navigate("/login", NavigateOptions::default());
    };
    
    view! {
        <nav class="navbar">
            <div class="navbar-brand">
                <A href="/" class="navbar-logo">
                    <span class="logo-icon">"🧠"</span>
                    <span class="logo-text">"TITO"</span>
                </A>
            </div>
            <div class="navbar-menu">
                <A href="/" class="nav-link" exact=true>
                    <span class="nav-icon">"📚"</span>
                    <span class="nav-text">"Decks"</span>
                </A>
                <A href="/study" class="nav-link">
                    <span class="nav-icon">"✏️"</span>
                    <span class="nav-text">"Study"</span>
                </A>
                <A href="/stats" class="nav-link">
                    <span class="nav-icon">"📊"</span>
                    <span class="nav-text">"Stats"</span>
                </A>
                <A href="/settings" class="nav-link">
                    <span class="nav-icon">"⚙️"</span>
                    <span class="nav-text">"Settings"</span>
                </A>
            </div>
            <div class="navbar-user">
                {move || user.get().map(|u| {
                    view! {
                        <span class="user-greeting">"👤 "{u.username}</span>
                    }
                })}
                <button class="logout-btn" on:click=handle_logout>
                    "Logout"
                </button>
            </div>
        </nav>
    }
}
