//! Login page component

use leptos::*;
use leptos_router::*;
use wasm_bindgen_futures::spawn_local;

use crate::api;
use crate::models::LoginRequest;
use crate::AuthContext;

/// Login page component
#[component]
pub fn LoginPage() -> impl IntoView {
    let auth = expect_context::<AuthContext>();
    let (username, set_username) = create_signal(String::new());
    let (password, set_password) = create_signal(String::new());
    let (error, set_error) = create_signal(Option::<String>::None);
    let (loading, set_loading) = create_signal(false);
    
    let navigate = use_navigate();
    let navigate_effect = navigate.clone();
    
    // Redirect if already logged in
    create_effect(move |_| {
        if auth.auth_checked.get() && auth.user.get().is_some() {
            navigate_effect("/", NavigateOptions::default());
        }
    });
    
    let handle_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        
        let username_val = username.get();
        let password_val = password.get();
        
        if username_val.is_empty() || password_val.is_empty() {
            set_error.set(Some("Please fill in all fields".to_string()));
            return;
        }
        
        set_loading.set(true);
        set_error.set(None);
        
        let navigate = navigate.clone();
        
        spawn_local(async move {
            let req = LoginRequest {
                username: username_val,
                password: password_val,
            };
            
            match api::login(req).await {
                Ok(response) => {
                    auth.set_user.set(Some(response.user));
                    navigate("/", NavigateOptions::default());
                }
                Err(e) => {
                    set_error.set(Some(e.message));
                    set_loading.set(false);
                }
            }
        });
    };
    
    view! {
        <div class="auth-page">
            <div class="auth-container">
                <div class="auth-header">
                    <h1 class="auth-title">"🧠 TITO"</h1>
                    <p class="auth-subtitle">"Spaced Repetition Flashcards"</p>
                </div>
                
                <form class="auth-form" on:submit=handle_submit>
                    <h2 class="form-title">"Sign In"</h2>
                    
                    {move || error.get().map(|e| view! {
                        <div class="auth-error">{e}</div>
                    })}
                    
                    <div class="form-group">
                        <label for="username">"Username"</label>
                        <input
                            type="text"
                            id="username"
                            placeholder="Enter your username"
                            prop:value=username
                            on:input=move |ev| set_username.set(event_target_value(&ev))
                            disabled=loading
                        />
                    </div>
                    
                    <div class="form-group">
                        <label for="password">"Password"</label>
                        <input
                            type="password"
                            id="password"
                            placeholder="Enter your password"
                            prop:value=password
                            on:input=move |ev| set_password.set(event_target_value(&ev))
                            disabled=loading
                        />
                    </div>
                    
                    <button
                        type="submit"
                        class="auth-button"
                        disabled=loading
                    >
                        {move || if loading.get() { "Signing in..." } else { "Sign In" }}
                    </button>
                </form>
                
                <div class="auth-footer">
                    <p>"Don't have an account? "<A href="/register" class="auth-link">"Sign up"</A></p>
                </div>
            </div>
        </div>
    }
}
