//! Study page - Review flashcards with spaced repetition
//! Supports normal mode (scheduled cards) and cram mode (all cards, infinite)

use leptos::*;
use leptos_router::*;
use uuid::Uuid;

use crate::api;
use crate::components::StudyCardView;
use crate::models::{ReviewRating, StudySession, SubmitReviewRequest};

/// Study page component
#[component]
pub fn StudyPage() -> impl IntoView {
    let query = use_query_map();
    
    let (session, set_session) = create_signal(StudySession::default());
    let (current_index, set_current_index) = create_signal(0usize);
    let (cards_studied, set_cards_studied) = create_signal(0usize);
    let (loading, set_loading) = create_signal(true);
    let (error, set_error) = create_signal(Option::<String>::None);
    let (study_start_time, set_study_start_time) = create_signal(0i64);
    let (cram_mode, set_cram_mode) = create_signal(false);
    let (total_rounds, set_total_rounds) = create_signal(0usize);
    
    // Get optional deck_id and cram from URL
    let deck_id = move || {
        query.with(|q| {
            q.get("deck_id")
                .and_then(|id| Uuid::parse_str(id).ok())
        })
    };
    
    let url_cram = move || {
        query.with(|q| {
            q.get("cram").map(|v| v == "true").unwrap_or(false)
        })
    };
    
    // Fetch study session
    let fetch_session = move |is_cram: bool| {
        let did = deck_id();
        spawn_local(async move {
            set_loading.set(true);
            set_cram_mode.set(is_cram);
            match api::get_study_session(did, is_cram).await {
                Ok(data) => {
                    set_session.set(data);
                    set_current_index.set(0);
                    set_study_start_time.set(js_sys::Date::now() as i64);
                    set_error.set(None);
                }
                Err(e) => {
                    set_error.set(Some(e.message));
                }
            }
            set_loading.set(false);
        });
    };
    
    // Initial fetch - check if cram mode from URL
    create_effect(move |_| {
        fetch_session(url_cram());
    });
    
    // Get current card
    let current_card = move || {
        let s = session.get();
        let idx = current_index.get();
        s.cards_to_study.get(idx).cloned()
    };
    
    // Check if session complete (one round)
    let is_round_complete = move || {
        let s = session.get();
        current_index.get() >= s.cards_to_study.len() && !s.cards_to_study.is_empty()
    };
    
    // Handle rating submission
    let handle_rate = move |rating: ReviewRating| {
        if let Some(card) = current_card() {
            let study_time = js_sys::Date::now() as i64 - study_start_time.get();
            let is_cram = cram_mode.get();
            
            spawn_local(async move {
                let req = SubmitReviewRequest {
                    card_id: card.card.id,
                    rating,
                    study_time_ms: Some(study_time),
                };
                
                match api::submit_review(req).await {
                    Ok(_) => {
                        set_cards_studied.update(|n| *n += 1);
                        set_current_index.update(|n| *n += 1);
                        set_study_start_time.set(js_sys::Date::now() as i64);
                    }
                    Err(e) => {
                        // In cram mode, continue even on error
                        if is_cram {
                            set_current_index.update(|n| *n += 1);
                        }
                        set_error.set(Some(e.message));
                    }
                }
            });
        }
    };
    
    // Handle continue studying (next round in cram mode)
    let handle_continue = move |_| {
        if cram_mode.get() {
            set_total_rounds.update(|n| *n += 1);
            fetch_session(true);
        } else {
            set_cards_studied.set(0);
            fetch_session(false);
        }
    };
    
    // Switch to cram mode
    let start_cram = move |_| {
        set_cards_studied.set(0);
        set_total_rounds.set(0);
        fetch_session(true);
    };
    
    // Switch to normal mode
    let start_normal = move |_| {
        set_cards_studied.set(0);
        set_total_rounds.set(0);
        fetch_session(false);
    };
    
    view! {
        <div class="page study-page">
            // Mode toggle header
            <div class="study-mode-toggle">
                <button
                    class=move || if !cram_mode.get() { "btn btn-mode active" } else { "btn btn-mode" }
                    on:click=start_normal
                >
                    "📅 Normal"
                </button>
                <button
                    class=move || if cram_mode.get() { "btn btn-mode active cram" } else { "btn btn-mode" }
                    on:click=start_cram
                >
                    "🔥 Cram Mode (Exam)"
                </button>
            </div>
            
            <Show when=move || cram_mode.get()>
                <div class="cram-banner">
                    <span class="cram-icon">"🔥"</span>
                    <span>"CRAM MODE - All cards, infinite rounds! Round: "{move || total_rounds.get() + 1}</span>
                    <span class="cram-stats">"Total studied: "{move || cards_studied.get()}</span>
                </div>
            </Show>
            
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
                        <p>"Loading study session..."</p>
                    </div>
                }
            >
                <Show
                    when=move || !session.get().cards_to_study.is_empty()
                    fallback=move || view! {
                        <div class="empty-state study-empty">
                            <div class="empty-icon">"🎉"</div>
                            <h2>"All caught up!"</h2>
                            <p>"No cards due for review. Try Cram Mode to study all cards!"</p>
                            <div class="empty-actions">
                                <A href="/" class="btn btn-secondary">"Back to Decks"</A>
                                <button class="btn btn-primary" on:click=start_cram>"🔥 Start Cram Mode"</button>
                            </div>
                        </div>
                    }
                >
                    <Show
                        when=move || is_round_complete()
                        fallback=move || {
                            current_card().map(|card| {
                                let total = session.get().cards_to_study.len();
                                view! {
                                    <StudyCardView
                                        study_card=card
                                        card_index=current_index.get()
                                        total_cards=total
                                        on_rate=handle_rate
                                    />
                                }
                            })
                        }
                    >
                        <div class="study-complete">
                            <div class="complete-icon">
                                {move || if cram_mode.get() { "🔥" } else { "🎉" }}
                            </div>
                            <h2 class="complete-title">
                                {move || if cram_mode.get() { 
                                    format!("Round {} Complete!", total_rounds.get() + 1)
                                } else { 
                                    "Congratulations!".to_string()
                                }}
                            </h2>
                            <p class="complete-message">
                                {move || if cram_mode.get() {
                                    "Ready for another round? Keep going!"
                                } else {
                                    "You've completed this study session."
                                }}
                            </p>
                            <div class="complete-stats">
                                <div class="stat">
                                    <span class="stat-value">{move || cards_studied.get()}</span>
                                    <span class="stat-label">"Total Cards Studied"</span>
                                </div>
                                <Show when=move || cram_mode.get()>
                                    <div class="stat">
                                        <span class="stat-value">{move || total_rounds.get() + 1}</span>
                                        <span class="stat-label">"Rounds Completed"</span>
                                    </div>
                                </Show>
                            </div>
                            <div class="complete-actions">
                                <a href="/" class="btn btn-secondary">"Back to Decks"</a>
                                <button
                                    class=move || if cram_mode.get() { "btn btn-primary cram-continue" } else { "btn btn-primary" }
                                    on:click=handle_continue
                                >
                                    {move || if cram_mode.get() { "🔥 Next Round!" } else { "Study More" }}
                                </button>
                            </div>
                        </div>
                    </Show>
                </Show>
            </Show>
        </div>
    }
}
