use leptos::*;
use leptos_router::*;

use crate::api;
use crate::components::flashcard::{Flashcard, RatingButtons};
use crate::components::header::Header;
use crate::models::{Card, ReviewCard};

#[component]
pub fn ReviewPage() -> impl IntoView {
    let params = use_params_map();
    let navigate = use_navigate();

    let deck_id = move || {
        params
            .get()
            .get("id")
            .and_then(|id| id.parse::<i32>().ok())
            .unwrap_or(0)
    };

    let (cards, set_cards) = create_signal(Vec::<Card>::new());
    let (current_index, set_current_index) = create_signal(0usize);
    let (show_back, set_show_back) = create_signal(false);
    let (loading, set_loading) = create_signal(true);
    let (reviewing, set_reviewing) = create_signal(false);
    let (error, set_error) = create_signal(Option::<String>::None);
    let (completed, set_completed) = create_signal(false);
    let (reviewed_count, set_reviewed_count) = create_signal(0usize);
    let (start_time, set_start_time) = create_signal(0i64);

    // Load due cards
    create_effect(move |_| {
        let id = deck_id();
        if id == 0 {
            return;
        }

        spawn_local(async move {
            set_loading.set(true);
            match api::get_due_cards(id).await {
                Ok(c) => {
                    if c.is_empty() {
                        set_completed.set(true);
                    }
                    set_cards.set(c);
                    set_error.set(None);
                }
                Err(e) => set_error.set(Some(e)),
            }
            set_loading.set(false);
            // Start timer
            if let Ok(now) = js_sys::Date::now() as i64 {
                set_start_time.set(now as i64);
            }
        });
    });

    let current_card = move || {
        let c = cards.get();
        let idx = current_index.get();
        c.get(idx).cloned()
    };

    let total_cards = move || cards.get().len();
    let remaining_cards = move || total_cards().saturating_sub(current_index.get());

    let flip_card = move |_| {
        set_show_back.set(!show_back.get());
    };

    let handle_rate = move |rating: i32| {
        if reviewing.get() {
            return;
        }

        if let Some(card) = current_card() {
            set_reviewing.set(true);

            // Calculate time taken
            let time_taken = if let Ok(now) = js_sys::Date::now() as i64 {
                Some((now - start_time.get()) as i32)
            } else {
                None
            };

            spawn_local(async move {
                match api::review_card(
                    card.id,
                    &ReviewCard {
                        rating,
                        time_taken_ms: time_taken,
                    },
                )
                .await
                {
                    Ok(_) => {
                        set_reviewed_count.update(|c| *c += 1);

                        // Move to next card
                        let next = current_index.get() + 1;
                        if next >= cards.get().len() {
                            set_completed.set(true);
                        } else {
                            set_current_index.set(next);
                            set_show_back.set(false);
                            // Reset timer
                            if let Ok(now) = js_sys::Date::now() as i64 {
                                set_start_time.set(now as i64);
                            }
                        }
                    }
                    Err(e) => set_error.set(Some(e)),
                }
                set_reviewing.set(false);
            });
        }
    };

    let go_back = {
        let navigate = navigate.clone();
        move |_| {
            navigate(&format!("/deck/{}", deck_id()), Default::default());
        }
    };

    view! {
        <div class="page review-page">
            <Header/>

            <div class="page-content">
                <Show when=move || error.get().is_some()>
                    <div class="error-banner">
                        {move || error.get().unwrap_or_default()}
                    </div>
                </Show>

                <Show
                    when=move || !loading.get()
                    fallback=|| view! {
                        <div class="loading">
                            <div class="loading-spinner"></div>
                            <p>"Loading cards..."</p>
                        </div>
                    }
                >
                    <Show
                        when=move || !completed.get()
                        fallback=move || view! {
                            <div class="review-complete">
                                <div class="complete-icon">"🎉"</div>
                                <h1>"Congratulations!"</h1>
                                <p class="complete-message">
                                    "You've completed your review session!"
                                </p>
                                <div class="complete-stats">
                                    <div class="complete-stat">
                                        <span class="complete-stat-value">{reviewed_count}</span>
                                        <span class="complete-stat-label">"Cards Reviewed"</span>
                                    </div>
                                </div>
                                <div class="complete-actions">
                                    <button class="btn btn-primary btn-large" on:click=go_back>
                                        "Back to Deck"
                                    </button>
                                    <A href="/" class="btn btn-secondary btn-large">
                                        "View All Decks"
                                    </A>
                                </div>
                            </div>
                        }
                    >
                        <div class="review-container">
                            <div class="review-progress">
                                <div class="progress-bar">
                                    <div
                                        class="progress-fill"
                                        style=move || format!(
                                            "width: {}%",
                                            if total_cards() > 0 {
                                                (current_index.get() as f64 / total_cards() as f64 * 100.0) as i32
                                            } else {
                                                0
                                            }
                                        )
                                    />
                                </div>
                                <div class="progress-text">
                                    <span>{move || current_index.get() + 1}</span>
                                    <span>" / "</span>
                                    <span>{total_cards}</span>
                                    <span class="progress-remaining">
                                        " ("{remaining_cards}" remaining)"
                                    </span>
                                </div>
                            </div>

                            <Show when=move || current_card().is_some()>
                                {move || {
                                    let card = current_card().unwrap();
                                    view! {
                                        <Flashcard
                                            card=card
                                            show_back=show_back.into()
                                            on_flip=Callback::new(flip_card)
                                        />
                                    }
                                }}
                            </Show>

                            <Show
                                when=move || show_back.get()
                                fallback=|| view! {
                                    <div class="show-answer-container">
                                        <button
                                            class="btn btn-primary btn-large"
                                            on:click=flip_card
                                        >
                                            "Show Answer"
                                        </button>
                                    </div>
                                }
                            >
                                <RatingButtons
                                    on_rate=Callback::new(handle_rate)
                                    disabled=reviewing.into()
                                />
                            </Show>
                        </div>
                    </Show>
                </Show>
            </div>
        </div>
    }
}

