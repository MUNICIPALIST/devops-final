use leptos::*;

use crate::models::Card;

#[component]
pub fn CardForm(
    #[prop(optional)] card: Option<Card>,
    #[prop(into)] on_submit: Callback<(String, String)>,
    #[prop(into)] on_cancel: Callback<()>,
) -> impl IntoView {
    let (front, set_front) = create_signal(card.as_ref().map(|c| c.front.clone()).unwrap_or_default());
    let (back, set_back) = create_signal(card.as_ref().map(|c| c.back.clone()).unwrap_or_default());

    let is_edit = card.is_some();
    let title = if is_edit { "Edit Card" } else { "Create Card" };

    let handle_submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        let f = front.get();
        let b = back.get();
        if !f.is_empty() && !b.is_empty() {
            on_submit.call((f, b));
        }
    };

    view! {
        <form class="card-form" on:submit=handle_submit>
            <h3 class="form-title">{title}</h3>

            <div class="form-group">
                <label class="form-label">"Front (Question)"</label>
                <textarea
                    class="form-textarea"
                    placeholder="Enter the question or prompt..."
                    rows="4"
                    prop:value=move || front.get()
                    on:input=move |ev| set_front.set(event_target_value(&ev))
                />
            </div>

            <div class="form-group">
                <label class="form-label">"Back (Answer)"</label>
                <textarea
                    class="form-textarea"
                    placeholder="Enter the answer..."
                    rows="4"
                    prop:value=move || back.get()
                    on:input=move |ev| set_back.set(event_target_value(&ev))
                />
            </div>

            <div class="form-actions">
                <button type="button" class="btn btn-secondary" on:click=move |_| on_cancel.call(())>
                    "Cancel"
                </button>
                <button type="submit" class="btn btn-primary">
                    {if is_edit { "Update Card" } else { "Create Card" }}
                </button>
            </div>
        </form>
    }
}

#[component]
pub fn DeckForm(
    #[prop(optional)] name: Option<String>,
    #[prop(optional)] description: Option<String>,
    #[prop(into)] on_submit: Callback<(String, Option<String>)>,
    #[prop(into)] on_cancel: Callback<()>,
) -> impl IntoView {
    let (deck_name, set_deck_name) = create_signal(name.unwrap_or_default());
    let (deck_desc, set_deck_desc) = create_signal(description.unwrap_or_default());

    let is_edit = deck_name.get_untracked().len() > 0;
    let title = if is_edit { "Edit Deck" } else { "Create Deck" };

    let handle_submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        let n = deck_name.get();
        let d = deck_desc.get();
        if !n.is_empty() {
            let desc = if d.is_empty() { None } else { Some(d) };
            on_submit.call((n, desc));
        }
    };

    view! {
        <form class="deck-form" on:submit=handle_submit>
            <h3 class="form-title">{title}</h3>

            <div class="form-group">
                <label class="form-label">"Deck Name"</label>
                <input
                    type="text"
                    class="form-input"
                    placeholder="Enter deck name..."
                    prop:value=move || deck_name.get()
                    on:input=move |ev| set_deck_name.set(event_target_value(&ev))
                />
            </div>

            <div class="form-group">
                <label class="form-label">"Description (optional)"</label>
                <textarea
                    class="form-textarea"
                    placeholder="Enter deck description..."
                    rows="3"
                    prop:value=move || deck_desc.get()
                    on:input=move |ev| set_deck_desc.set(event_target_value(&ev))
                />
            </div>

            <div class="form-actions">
                <button type="button" class="btn btn-secondary" on:click=move |_| on_cancel.call(())>
                    "Cancel"
                </button>
                <button type="submit" class="btn btn-primary">
                    {if is_edit { "Update Deck" } else { "Create Deck" }}
                </button>
            </div>
        </form>
    }
}

