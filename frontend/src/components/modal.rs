//! Modal dialog components

use leptos::*;

/// Generic modal container
#[component]
pub fn Modal(
    #[prop(into)] show: Signal<bool>,
    #[prop(into)] on_close: Callback<()>,
    children: ChildrenFn,
) -> impl IntoView {
    view! {
        <Show when=move || show.get()>
            <div class="modal-overlay" on:click=move |_| on_close.call(())>
                <div class="modal-content" on:click=|ev| ev.stop_propagation()>
                    <button
                        class="modal-close"
                        on:click=move |_| on_close.call(())
                    >
                        "×"
                    </button>
                    {children()}
                </div>
            </div>
        </Show>
    }
}

/// Confirmation dialog
#[component]
pub fn ConfirmDialog(
    #[prop(into)] show: Signal<bool>,
    title: &'static str,
    #[prop(into)] message: String,
    #[prop(into)] on_confirm: Callback<()>,
    #[prop(into)] on_cancel: Callback<()>,
) -> impl IntoView {
    let msg = message.clone();
    view! {
        <Show when=move || show.get()>
            <div class="modal-overlay" on:click=move |_| on_cancel.call(())>
                <div class="modal-content confirm-dialog" on:click=|ev| ev.stop_propagation()>
                    <h3 class="confirm-title">{title}</h3>
                    <p class="confirm-message">{msg.clone()}</p>
                    <div class="confirm-actions">
                        <button
                            class="btn btn-secondary"
                            on:click=move |_| on_cancel.call(())
                        >
                            "Cancel"
                        </button>
                        <button
                            class="btn btn-danger"
                            on:click=move |_| on_confirm.call(())
                        >
                            "Delete"
                        </button>
                    </div>
                </div>
            </div>
        </Show>
    }
}

/// Deck form modal
#[component]
pub fn DeckFormModal(
    #[prop(into)] show: Signal<bool>,
    #[prop(optional, into)] initial_name: String,
    #[prop(optional, into)] initial_description: String,
    is_edit: bool,
    #[prop(into)] on_submit: Callback<(String, Option<String>)>,
    #[prop(into)] on_cancel: Callback<()>,
) -> impl IntoView {
    let (name, set_name) = create_signal(initial_name);
    let (description, set_description) = create_signal(initial_description);
    
    let title = if is_edit { "Edit Deck" } else { "Create New Deck" };
    
    let handle_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let desc = if description.get().is_empty() {
            None
        } else {
            Some(description.get())
        };
        on_submit.call((name.get(), desc));
    };
    
    view! {
        <Show when=move || show.get()>
            <div class="modal-overlay" on:click=move |_| on_cancel.call(())>
                <div class="modal-content" on:click=|ev| ev.stop_propagation()>
                    <button
                        class="modal-close"
                        on:click=move |_| on_cancel.call(())
                    >
                        "×"
                    </button>
                    
                    <form class="deck-form" on:submit=handle_submit>
                        <h3 class="form-title">{title}</h3>
                        
                        <div class="form-group">
                            <label for="deck-name">"Deck Name"</label>
                            <input
                                type="text"
                                id="deck-name"
                                class="form-input"
                                placeholder="e.g., Spanish Vocabulary"
                                prop:value=move || name.get()
                                on:input=move |ev| set_name.set(event_target_value(&ev))
                                required
                            />
                        </div>
                        
                        <div class="form-group">
                            <label for="deck-description">"Description (optional)"</label>
                            <textarea
                                id="deck-description"
                                class="form-input"
                                rows="3"
                                placeholder="What is this deck about?"
                                prop:value=move || description.get()
                                on:input=move |ev| set_description.set(event_target_value(&ev))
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
                                {if is_edit { "Save Changes" } else { "Create Deck" }}
                            </button>
                        </div>
                    </form>
                </div>
            </div>
        </Show>
    }
}
