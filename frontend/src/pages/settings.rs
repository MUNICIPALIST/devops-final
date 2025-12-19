//! Settings page - Configure application preferences

use leptos::*;

use crate::api;
use crate::models::{Settings, UpdateSettingsRequest};

/// Settings page component
#[component]
pub fn SettingsPage() -> impl IntoView {
    let (_settings, set_settings) = create_signal(Settings::default());
    let (loading, set_loading) = create_signal(true);
    let (saving, set_saving) = create_signal(false);
    let (error, set_error) = create_signal(Option::<String>::None);
    let (success, set_success) = create_signal(false);
    
    // Form state
    let (new_cards, set_new_cards) = create_signal(20i32);
    let (max_reviews, set_max_reviews) = create_signal(100i32);
    let (learn_ahead, set_learn_ahead) = create_signal(20i32);
    let (show_timer, set_show_timer) = create_signal(true);
    let (theme, set_theme) = create_signal("dark".to_string());
    
    // Fetch settings on mount
    create_effect(move |_| {
        spawn_local(async move {
            set_loading.set(true);
            match api::get_settings().await {
                Ok(data) => {
                    set_new_cards.set(data.new_cards_per_day);
                    set_max_reviews.set(data.max_reviews_per_day);
                    set_learn_ahead.set(data.learn_ahead_minutes);
                    set_show_timer.set(data.show_timer);
                    set_theme.set(data.theme.clone());
                    set_settings.set(data);
                    set_error.set(None);
                }
                Err(e) => {
                    set_error.set(Some(e.message));
                }
            }
            set_loading.set(false);
        });
    });
    
    // Save settings handler
    let handle_save = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        
        spawn_local(async move {
            set_saving.set(true);
            set_success.set(false);
            
            let req = UpdateSettingsRequest {
                new_cards_per_day: Some(new_cards.get()),
                max_reviews_per_day: Some(max_reviews.get()),
                learn_ahead_minutes: Some(learn_ahead.get()),
                show_timer: Some(show_timer.get()),
                theme: Some(theme.get()),
            };
            
            match api::update_settings(req).await {
                Ok(data) => {
                    set_settings.set(data);
                    set_success.set(true);
                    set_error.set(None);
                }
                Err(e) => {
                    set_error.set(Some(e.message));
                }
            }
            
            set_saving.set(false);
        });
    };
    
    view! {
        <div class="page settings-page">
            <header class="page-header">
                <h1>"Settings"</h1>
            </header>
            
            {move || error.get().map(|e| view! {
                <div class="error-banner">
                    <span>{e}</span>
                    <button on:click=move |_| set_error.set(None)>"×"</button>
                </div>
            })}
            
            {move || if success.get() {
                Some(view! {
                    <div class="success-banner">
                        <span>"Settings saved successfully!"</span>
                        <button on:click=move |_| set_success.set(false)>"×"</button>
                    </div>
                })
            } else {
                None
            }}
            
            <Show
                when=move || !loading.get()
                fallback=|| view! {
                    <div class="loading">
                        <div class="spinner" />
                        <p>"Loading settings..."</p>
                    </div>
                }
            >
                <form class="settings-form" on:submit=handle_save>
                    <section class="settings-section">
                        <h2>"Study Options"</h2>
                        
                        <div class="form-group">
                            <label for="new-cards">"New cards per day"</label>
                            <input
                                type="number"
                                id="new-cards"
                                class="form-input"
                                min="1"
                                max="100"
                                prop:value=move || new_cards.get()
                                on:input=move |ev| {
                                    if let Ok(val) = event_target_value(&ev).parse() {
                                        set_new_cards.set(val);
                                    }
                                }
                            />
                            <span class="form-hint">"Number of new cards to introduce each day"</span>
                        </div>
                        
                        <div class="form-group">
                            <label for="max-reviews">"Maximum reviews per day"</label>
                            <input
                                type="number"
                                id="max-reviews"
                                class="form-input"
                                min="1"
                                max="500"
                                prop:value=move || max_reviews.get()
                                on:input=move |ev| {
                                    if let Ok(val) = event_target_value(&ev).parse() {
                                        set_max_reviews.set(val);
                                    }
                                }
                            />
                            <span class="form-hint">"Maximum number of cards to review in a day"</span>
                        </div>
                        
                        <div class="form-group">
                            <label for="learn-ahead">"Learn ahead time (minutes)"</label>
                            <input
                                type="number"
                                id="learn-ahead"
                                class="form-input"
                                min="0"
                                max="120"
                                prop:value=move || learn_ahead.get()
                                on:input=move |ev| {
                                    if let Ok(val) = event_target_value(&ev).parse() {
                                        set_learn_ahead.set(val);
                                    }
                                }
                            />
                            <span class="form-hint">"Show cards that will be due within this time"</span>
                        </div>
                    </section>
                    
                    <section class="settings-section">
                        <h2>"Display Options"</h2>
                        
                        <div class="form-group form-checkbox">
                            <label>
                                <input
                                    type="checkbox"
                                    prop:checked=move || show_timer.get()
                                    on:change=move |ev| set_show_timer.set(event_target_checked(&ev))
                                />
                                <span>"Show study timer"</span>
                            </label>
                            <span class="form-hint">"Display time spent on each card"</span>
                        </div>
                        
                        <div class="form-group">
                            <label for="theme">"Theme"</label>
                            <select
                                id="theme"
                                class="form-input form-select"
                                prop:value=move || theme.get()
                                on:change=move |ev| set_theme.set(event_target_value(&ev))
                            >
                                <option value="dark">"Dark"</option>
                                <option value="light">"Light"</option>
                                <option value="system">"System"</option>
                            </select>
                        </div>
                    </section>
                    
                    <div class="form-actions">
                        <button
                            type="submit"
                            class="btn btn-primary"
                            disabled=move || saving.get()
                        >
                            {move || if saving.get() { "Saving..." } else { "Save Settings" }}
                        </button>
                    </div>
                </form>
            </Show>
        </div>
    }
}
