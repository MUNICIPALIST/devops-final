//! Study card component for the review session

use leptos::*;
use wasm_bindgen::prelude::*;

use crate::models::{ReviewRating, StudyCard};

/// Interactive study card for reviewing
#[component]
pub fn StudyCardView(
    study_card: StudyCard,
    card_index: usize,
    total_cards: usize,
    #[prop(into)] on_rate: Callback<ReviewRating>,
) -> impl IntoView {
    let (show_answer, set_show_answer) = create_signal(false);
    let (flip_class, set_flip_class) = create_signal("".to_string());
    
    let front = study_card.card.front.clone();
    let back = study_card.card.back.clone();
    let deck_name = study_card.deck_name.clone();
    
    let handle_show_answer = move || {
        set_flip_class.set("flipped".to_string());
        set_show_answer.set(true);
    };
    
    let handle_rate = move |rating: ReviewRating| {
        on_rate.call(rating);
    };
    
    // Keyboard event handler
    let on_rate_clone = on_rate.clone();
    create_effect(move |_| {
        let show = show_answer.get();
        let on_rate = on_rate_clone.clone();
        
        let closure = Closure::<dyn Fn(web_sys::KeyboardEvent)>::new(move |event: web_sys::KeyboardEvent| {
            let key = event.key();
            
            if !show {
                // Not showing answer yet - Space to reveal
                if key == " " || key == "Space" {
                    event.prevent_default();
                    set_flip_class.set("flipped".to_string());
                    set_show_answer.set(true);
                }
            } else {
                // Answer is shown - 1-4 to rate
                match key.as_str() {
                    "1" => {
                        event.prevent_default();
                        on_rate.call(ReviewRating::Again);
                    }
                    "2" => {
                        event.prevent_default();
                        on_rate.call(ReviewRating::Hard);
                    }
                    "3" => {
                        event.prevent_default();
                        on_rate.call(ReviewRating::Good);
                    }
                    "4" => {
                        event.prevent_default();
                        on_rate.call(ReviewRating::Easy);
                    }
                    _ => {}
                }
            }
        });
        
        let window = web_sys::window().unwrap();
        let _ = window.add_event_listener_with_callback(
            "keydown",
            closure.as_ref().unchecked_ref(),
        );
        
        // Store closure to prevent it from being dropped
        on_cleanup(move || {
            let window = web_sys::window().unwrap();
            let _ = window.remove_event_listener_with_callback(
                "keydown",
                closure.as_ref().unchecked_ref(),
            );
        });
    });
    
    view! {
        <div class="study-container" tabindex="0">
            <div class="study-progress">
                <span class="progress-text">
                    "Card " {card_index + 1} " of " {total_cards}
                </span>
                <div class="progress-bar">
                    <div
                        class="progress-fill"
                        style=move || format!("width: {}%", ((card_index + 1) as f64 / total_cards as f64) * 100.0)
                    />
                </div>
            </div>
            
            <div class="study-deck-name">{deck_name}</div>
            
            <div class=move || format!("study-card {}", flip_class.get())>
                <div class="study-card-inner">
                    <div class="study-card-front">
                        <div class="card-content">
                            <p class="card-text">{front.clone()}</p>
                        </div>
                    </div>
                    
                    <div class="study-card-back">
                        <div class="card-content">
                            <div class="card-question">
                                <span class="label">"Q:"</span>
                                <p>{front.clone()}</p>
                            </div>
                            <div class="card-answer">
                                <span class="label">"A:"</span>
                                <p class="card-text">{back.clone()}</p>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
            
            <div class="study-actions">
                <Show
                    when=move || !show_answer.get()
                    fallback=move || view! {
                        <div class="rating-buttons">
                            <button
                                class="btn btn-again"
                                on:click=move |_| handle_rate(ReviewRating::Again)
                            >
                                <span class="btn-label">"1 Again"</span>
                                <span class="btn-hint">"< 1min"</span>
                            </button>
                            <button
                                class="btn btn-hard"
                                on:click=move |_| handle_rate(ReviewRating::Hard)
                            >
                                <span class="btn-label">"2 Hard"</span>
                                <span class="btn-hint">"< 10min"</span>
                            </button>
                            <button
                                class="btn btn-good"
                                on:click=move |_| handle_rate(ReviewRating::Good)
                            >
                                <span class="btn-label">"3 Good"</span>
                                <span class="btn-hint">"1 day"</span>
                            </button>
                            <button
                                class="btn btn-easy"
                                on:click=move |_| handle_rate(ReviewRating::Easy)
                            >
                                <span class="btn-label">"4 Easy"</span>
                                <span class="btn-hint">"4 days"</span>
                            </button>
                        </div>
                    }
                >
                    <button
                        class="btn btn-show-answer"
                        on:click=move |_| handle_show_answer()
                    >
                        "Show Answer"
                    </button>
                </Show>
            </div>
            
            <div class="study-shortcuts">
                <span class="shortcut-hint">"Keyboard: Space = Show Answer / 1-4 = Rate"</span>
            </div>
        </div>
    }
}

/// Study session complete view
#[component]
pub fn StudyComplete(
    cards_studied: usize,
    #[prop(into)] on_continue: Callback<()>,
    #[prop(optional)] cram_mode: bool,
    #[prop(optional)] round: usize,
) -> impl IntoView {
    view! {
        <div class="study-complete">
            <div class="complete-icon">
                {if cram_mode { "🔥" } else { "🎉" }}
            </div>
            <h2 class="complete-title">
                {if cram_mode { 
                    format!("Round {} Complete!", round)
                } else { 
                    "Congratulations!".to_string()
                }}
            </h2>
            <p class="complete-message">
                {if cram_mode {
                    "Ready for another round? Keep going!"
                } else {
                    "You've completed this study session."
                }}
            </p>
            <div class="complete-stats">
                <div class="stat">
                    <span class="stat-value">{cards_studied}</span>
                    <span class="stat-label">"Total Cards Studied"</span>
                </div>
                {if cram_mode {
                    Some(view! {
                        <div class="stat">
                            <span class="stat-value">{round}</span>
                            <span class="stat-label">"Rounds Completed"</span>
                        </div>
                    })
                } else {
                    None
                }}
            </div>
            <div class="complete-actions">
                <a href="/" class="btn btn-secondary">"Back to Decks"</a>
                <button
                    class="btn btn-primary cram-continue"
                    on:click=move |_| on_continue.call(())
                >
                    {if cram_mode { "🔥 Next Round!" } else { "Study More" }}
                </button>
            </div>
        </div>
    }
}
