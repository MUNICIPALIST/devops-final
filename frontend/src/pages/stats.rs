//! Statistics page - View learning progress

use leptos::*;

use crate::api;
use crate::components::StatsPanel;
use crate::models::OverallStats;

/// Statistics page component
#[component]
pub fn StatsPage() -> impl IntoView {
    let (stats, set_stats) = create_signal(OverallStats::default());
    let (loading, set_loading) = create_signal(true);
    let (error, set_error) = create_signal(Option::<String>::None);
    
    // Fetch stats on mount
    create_effect(move |_| {
        spawn_local(async move {
            set_loading.set(true);
            match api::get_stats().await {
                Ok(data) => {
                    set_stats.set(data);
                    set_error.set(None);
                }
                Err(e) => {
                    set_error.set(Some(e.message));
                }
            }
            set_loading.set(false);
        });
    });
    
    view! {
        <div class="page stats-page">
            <header class="page-header">
                <h1>"Statistics"</h1>
            </header>
            
            {move || error.get().map(|e| view! {
                <div class="error-banner">
                    <span>{e}</span>
                    <button on:click=move |_| set_error.set(None)>"×"</button>
                </div>
            })}
            
            <Show
                when=move || !loading.get()
                fallback=|| view! {
                    <div class="loading">
                        <div class="spinner" />
                        <p>"Loading statistics..."</p>
                    </div>
                }
            >
                <StatsPanel stats=stats.get() />
            </Show>
        </div>
    }
}
