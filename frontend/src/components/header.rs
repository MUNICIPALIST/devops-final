use leptos::*;
use leptos_router::*;

#[component]
pub fn Header() -> impl IntoView {
    view! {
        <header class="header">
            <div class="header-content">
                <A href="/" class="logo">
                    <span class="logo-icon">"📚"</span>
                    <span class="logo-text">"TITO"</span>
                </A>
                <nav class="nav">
                    <A href="/" class="nav-link">"Decks"</A>
                    <A href="/stats" class="nav-link">"Statistics"</A>
                    <A href="/settings" class="nav-link">"Settings"</A>
                </nav>
            </div>
        </header>
    }
}

