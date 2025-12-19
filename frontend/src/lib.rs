//! TITO Frontend - Flashcard Spaced Repetition App
//! 
//! A modern flashcard application built with Leptos and WebAssembly.

pub mod api;
pub mod components;
pub mod models;
pub mod pages;

use leptos::*;
use leptos_router::*;
use wasm_bindgen_futures::spawn_local;

use components::Navbar;
use models::User;
use pages::*;

/// Global auth context
#[derive(Clone, Copy)]
pub struct AuthContext {
    pub user: ReadSignal<Option<User>>,
    pub set_user: WriteSignal<Option<User>>,
    pub auth_checked: ReadSignal<bool>,
}

/// Main application component with authentication
#[component]
pub fn App() -> impl IntoView {
    // Auth state
    let (user, set_user) = create_signal(Option::<User>::None);
    let (auth_checked, set_auth_checked) = create_signal(false);
    
    // Provide auth context
    let auth_context = AuthContext {
        user,
        set_user,
        auth_checked,
    };
    provide_context(auth_context);
    
    // Check for existing token on mount - only run once
    spawn_local(async move {
        if api::is_authenticated() {
            match api::get_me().await {
                Ok(u) => {
                    set_user.set(Some(u));
                }
                Err(_) => {
                    api::clear_token();
                }
            }
        }
        set_auth_checked.set(true);
    });
    
    view! {
        <Router>
            <Show
                when=move || auth_checked.get()
                fallback=|| view! {
                    <div class="loading-screen">
                        <div class="loading-spinner"></div>
                        <p>"Loading..."</p>
                    </div>
                }
            >
                <Routes>
                    // Public routes
                    <Route path="/login" view=LoginPage />
                    <Route path="/register" view=RegisterPage />
                    // Protected routes
                    <Route path="/" view=ProtectedHome />
                    <Route path="/deck/:id" view=ProtectedDeckDetail />
                    <Route path="/study" view=ProtectedStudy />
                    <Route path="/stats" view=ProtectedStats />
                    <Route path="/settings" view=ProtectedSettings />
                    // Catch all
                    <Route path="/*" view=|| view! { <Redirect path="/" /> } />
                </Routes>
            </Show>
        </Router>
    }
}

/// Authenticated layout with navbar
#[component]
fn AuthenticatedLayout(children: Children) -> impl IntoView {
    let auth = expect_context::<AuthContext>();
    let navigate = use_navigate();
    
    // Redirect to login if not authenticated
    create_effect(move |_| {
        if auth.auth_checked.get() && auth.user.get().is_none() {
            navigate("/login", NavigateOptions::default());
        }
    });
    
    let user_signal = Signal::derive(move || auth.user.get());
    
    // Pre-render children to avoid closure issues
    let children_fragment = children();
    
    view! {
        <Show
            when=move || auth.user.get().is_some()
            fallback=|| view! {
                <div class="loading-screen">
                    <p>"Redirecting..."</p>
                </div>
            }
        >
            <div class="app">
                <Navbar user=user_signal />
                <main class="main-content">
                    {children_fragment.clone()}
                </main>
            </div>
        </Show>
    }
}

/// Protected Home page
#[component]
fn ProtectedHome() -> impl IntoView {
    view! {
        <AuthenticatedLayout>
            <HomePage />
        </AuthenticatedLayout>
    }
}

/// Protected Deck Detail page
#[component]
fn ProtectedDeckDetail() -> impl IntoView {
    view! {
        <AuthenticatedLayout>
            <DeckDetailPage />
        </AuthenticatedLayout>
    }
}

/// Protected Study page
#[component]
fn ProtectedStudy() -> impl IntoView {
    view! {
        <AuthenticatedLayout>
            <StudyPage />
        </AuthenticatedLayout>
    }
}

/// Protected Stats page
#[component]
fn ProtectedStats() -> impl IntoView {
    view! {
        <AuthenticatedLayout>
            <StatsPage />
        </AuthenticatedLayout>
    }
}

/// Protected Settings page
#[component]
fn ProtectedSettings() -> impl IntoView {
    view! {
        <AuthenticatedLayout>
            <SettingsPage />
        </AuthenticatedLayout>
    }
}

/// Mount the application
pub fn main() {
    // Initialize panic hook for better error messages
    console_error_panic_hook::set_once();
    
    // Initialize logging
    let _ = console_log::init_with_level(log::Level::Debug);
    
    log::info!("🧠 TITO App starting...");
    
    // Mount the app
    mount_to_body(|| view! { <App /> });
}
