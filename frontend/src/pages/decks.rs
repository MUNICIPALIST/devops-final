use leptos::*;

use crate::api;
use crate::components::card_form::DeckForm;
use crate::components::deck_card::DeckCard;
use crate::components::header::Header;
use crate::components::modal::Modal;
use crate::models::{CreateDeck, DeckWithStats, UpdateDeck};

#[component]
pub fn DecksPage() -> impl IntoView {
    let (decks, set_decks) = create_signal(Vec::<DeckWithStats>::new());
    let (loading, set_loading) = create_signal(true);
    let (error, set_error) = create_signal(Option::<String>::None);
    let (show_modal, set_show_modal) = create_signal(false);
    let (editing_deck, set_editing_deck) = create_signal(Option::<DeckWithStats>::None);

    // Load decks on mount
    create_effect(move |_| {
        spawn_local(async move {
            set_loading.set(true);
            match api::get_decks().await {
                Ok(d) => {
                    set_decks.set(d);
                    set_error.set(None);
                }
                Err(e) => set_error.set(Some(e)),
            }
            set_loading.set(false);
        });
    });

    let open_create_modal = move |_| {
        set_editing_deck.set(None);
        set_show_modal.set(true);
    };

    let open_edit_modal = move |deck_id: i32| {
        if let Some(deck) = decks.get().into_iter().find(|d| d.deck.id == deck_id) {
            set_editing_deck.set(Some(deck));
            set_show_modal.set(true);
        }
    };

    let close_modal = move |_| {
        set_show_modal.set(false);
        set_editing_deck.set(None);
    };

    let handle_submit = move |(name, description): (String, Option<String>)| {
        spawn_local(async move {
            let result = if let Some(deck) = editing_deck.get() {
                api::update_deck(
                    deck.deck.id,
                    &UpdateDeck {
                        name: Some(name),
                        description,
                        parent_id: None,
                    },
                )
                .await
            } else {
                api::create_deck(&CreateDeck {
                    name,
                    description,
                    parent_id: None,
                })
                .await
            };

            match result {
                Ok(_) => {
                    // Reload decks
                    if let Ok(d) = api::get_decks().await {
                        set_decks.set(d);
                    }
                    set_show_modal.set(false);
                    set_editing_deck.set(None);
                }
                Err(e) => set_error.set(Some(e)),
            }
        });
    };

    let handle_delete = move |deck_id: i32| {
        spawn_local(async move {
            match api::delete_deck(deck_id).await {
                Ok(_) => {
                    set_decks.update(|d| d.retain(|deck| deck.deck.id != deck_id));
                }
                Err(e) => set_error.set(Some(e)),
            }
        });
    };

    view! {
        <div class="page decks-page">
            <Header/>

            <div class="page-content">
                <div class="page-header">
                    <h1 class="page-title">"Your Decks"</h1>
                    <button class="btn btn-primary" on:click=open_create_modal>
                        <span>"+ Create Deck"</span>
                    </button>
                </div>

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
                            <p>"Loading decks..."</p>
                        </div>
                    }
                >
                    <Show
                        when=move || !decks.get().is_empty()
                        fallback=|| view! {
                            <div class="empty-state">
                                <div class="empty-icon">"📚"</div>
                                <h2>"No decks yet"</h2>
                                <p>"Create your first deck to start learning!"</p>
                            </div>
                        }
                    >
                        <div class="decks-grid">
                            <For
                                each=move || decks.get()
                                key=|deck| deck.deck.id
                                children=move |deck| {
                                    view! {
                                        <DeckCard
                                            deck=deck
                                            on_edit=Callback::new(open_edit_modal)
                                            on_delete=Callback::new(handle_delete)
                                        />
                                    }
                                }
                            />
                        </div>
                    </Show>
                </Show>
            </div>

            <Modal
                show=show_modal.into()
                on_close=Callback::new(close_modal)
                title=move || {
                    if editing_deck.get().is_some() {
                        "Edit Deck".to_string()
                    } else {
                        "Create Deck".to_string()
                    }
                }
            >
                <DeckForm
                    name=editing_deck.get().map(|d| d.deck.name)
                    description=editing_deck.get().and_then(|d| d.deck.description)
                    on_submit=Callback::new(handle_submit)
                    on_cancel=Callback::new(close_modal)
                />
            </Modal>
        </div>
    }
}

