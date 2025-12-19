//! Register page component

use leptos::*;
use leptos_router::*;
use wasm_bindgen_futures::spawn_local;

use crate::api;
use crate::models::RegisterRequest;
use crate::AuthContext;

/// Register page component
#[component]
pub fn RegisterPage() -> impl IntoView {
    let auth = expect_context::<AuthContext>();
    let (username, set_username) = create_signal(String::new());
    let (password, set_password) = create_signal(String::new());
    let (confirm_password, set_confirm_password) = create_signal(String::new());
    let (email, set_email) = create_signal(String::new());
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
        let confirm_password_val = confirm_password.get();
        let email_val = email.get();
        
        // Validation
        if username_val.is_empty() || password_val.is_empty() {
            set_error.set(Some("Please fill in all required fields".to_string()));
            return;
        }
        
        if username_val.len() < 3 {
            set_error.set(Some("Username must be at least 3 characters".to_string()));
            return;
        }
        
        if password_val.len() < 6 {
            set_error.set(Some("Password must be at least 6 characters".to_string()));
            return;
        }
        
        if password_val != confirm_password_val {
            set_error.set(Some("Passwords do not match".to_string()));
            return;
        }
        
        set_loading.set(true);
        set_error.set(None);
        
        let navigate = navigate.clone();
        
        spawn_local(async move {
            let req = RegisterRequest {
                username: username_val,
                password: password_val,
                email: if email_val.is_empty() { None } else { Some(email_val) },
            };
            
            match api::register(req).await {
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
                    <h2 class="form-title">"Create Account"</h2>
                    
                    {move || error.get().map(|e| view! {
                        <div class="auth-error">{e}</div>
                    })}
                    
                    <div class="form-group">
                        <label for="username">"Username" <span class="required">"*"</span></label>
                        <input
                            type="text"
                            id="username"
                            placeholder="Choose a username (min 3 characters)"
                            prop:value=username
                            on:input=move |ev| set_username.set(event_target_value(&ev))
                            disabled=loading
                        />
                    </div>
                    
                    <div class="form-group">
                        <label for="email">"Email" <span class="optional">"(optional)"</span></label>
                        <input
                            type="email"
                            id="email"
                            placeholder="Enter your email"
                            prop:value=email
                            on:input=move |ev| set_email.set(event_target_value(&ev))
                            disabled=loading
                        />
                    </div>
                    
                    <div class="form-group">
                        <label for="password">"Password" <span class="required">"*"</span></label>
                        <input
                            type="password"
                            id="password"
                            placeholder="Choose a password (min 6 characters)"
                            prop:value=password
                            on:input=move |ev| set_password.set(event_target_value(&ev))
                            disabled=loading
                        />
                    </div>
                    
                    <div class="form-group">
                        <label for="confirm-password">"Confirm Password" <span class="required">"*"</span></label>
                        <input
                            type="password"
                            id="confirm-password"
                            placeholder="Confirm your password"
                            prop:value=confirm_password
                            on:input=move |ev| set_confirm_password.set(event_target_value(&ev))
                            disabled=loading
                        />
                    </div>
                    
                    <button
                        type="submit"
                        class="auth-button"
                        disabled=loading
                    >
                        {move || if loading.get() { "Creating account..." } else { "Create Account" }}
                    </button>
                </form>
                
                <div class="auth-footer">
                    <p>"Already have an account? "<A href="/login" class="auth-link">"Sign in"</A></p>
                </div>
            </div>
        </div>
    }
}
