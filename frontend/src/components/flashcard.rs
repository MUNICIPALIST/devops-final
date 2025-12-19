//! Flashcard component for displaying and editing cards

use leptos::*;

use crate::models::Card;

/// Flashcard display component
#[component]
pub fn Flashcard(
    card: Card,
    #[prop(into)] on_edit: Callback<()>,
    #[prop(into)] on_delete: Callback<()>,
) -> impl IntoView {
    let (show_back, set_show_back) = create_signal(false);
    
    let front = card.front.clone();
    let back = card.back.clone();
    
    view! {
        <div class="flashcard-item">
            <div class="flashcard-content">
                <div class="flashcard-front">
                    <span class="label">"Front"</span>
                    <p>{front}</p>
                </div>
                
                <Show
                    when=move || show_back.get()
                    fallback=move || view! {
                        <button
                            class="btn btn-link"
                            on:click=move |_| set_show_back.set(true)
                        >
                            "Show Answer"
                        </button>
                    }
                >
                    <div class="flashcard-back">
                        <span class="label">"Back"</span>
                        <p>{back.clone()}</p>
                    </div>
                </Show>
            </div>
            
            <div class="flashcard-actions">
                <button
                    class="btn btn-icon"
                    title="Edit"
                    on:click=move |_| on_edit.call(())
                >
                    "✏️"
                </button>
                <button
                    class="btn btn-icon btn-danger"
                    title="Delete"
                    on:click=move |_| on_delete.call(())
                >
                    "🗑️"
                </button>
            </div>
        </div>
    }
}

/// Card form for creating/editing cards
#[component]
pub fn CardForm(
    #[prop(optional)] card: Option<Card>,
    #[prop(into)] on_submit: Callback<(String, String)>,
    #[prop(into)] on_cancel: Callback<()>,
) -> impl IntoView {
    let initial_front = card.as_ref().map(|c| c.front.clone()).unwrap_or_default();
    let initial_back = card.as_ref().map(|c| c.back.clone()).unwrap_or_default();
    
    let (front, set_front) = create_signal(initial_front);
    let (back, set_back) = create_signal(initial_back);
    
    let is_edit = card.is_some();
    let title = if is_edit { "Edit Card" } else { "New Card" };
    
    let handle_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        on_submit.call((front.get(), back.get()));
    };
    
    view! {
        <form class="card-form" on:submit=handle_submit>
            <h3 class="form-title">{title}</h3>
            
            <div class="form-group">
                <label for="front">"Front (Question)"</label>
                <textarea
                    id="front"
                    class="form-input"
                    rows="3"
                    placeholder="Enter the question or prompt..."
                    prop:value=move || front.get()
                    on:input=move |ev| set_front.set(event_target_value(&ev))
                    required
                />
            </div>
            
            <div class="form-group">
                <label for="back">"Back (Answer)"</label>
                <textarea
                    id="back"
                    class="form-input"
                    rows="3"
                    placeholder="Enter the answer..."
                    prop:value=move || back.get()
                    on:input=move |ev| set_back.set(event_target_value(&ev))
                    required
                />
            </div>
            
            <div class="form-actions">
                <button
                    type="button"
                    class="btn btn-secondary"
                    on:click=move |_| on_cancel.call(())
                >
                    "Cancel"
                </button>
                <button type="submit" class="btn btn-primary">
                    {if is_edit { "Save Changes" } else { "Create Card" }}
                </button>
            </div>
        </form>
    }
}
