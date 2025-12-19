//! Home page - Deck list and overview

use leptos::*;
use uuid::Uuid;

use crate::api;
use crate::components::{DeckCard, DeckFormModal, ConfirmDialog};
use crate::models::{CreateDeckRequest, DeckWithStats, UpdateDeckRequest};

/// Home page component
#[component]
pub fn HomePage() -> impl IntoView {
    let (decks, set_decks) = create_signal(Vec::<DeckWithStats>::new());
    let (loading, set_loading) = create_signal(true);
    let (error, set_error) = create_signal(Option::<String>::None);
    
    // Modal states
    let (show_create_modal, set_show_create_modal) = create_signal(false);
    let (edit_deck, set_edit_deck) = create_signal(Option::<DeckWithStats>::None);
    let (delete_deck_id, set_delete_deck_id) = create_signal(Option::<Uuid>::None);
    
    // Fetch decks on mount
    let fetch_decks = move || {
        spawn_local(async move {
            set_loading.set(true);
            match api::get_decks().await {
                Ok(data) => {
                    set_decks.set(data);
                    set_error.set(None);
                }
                Err(e) => {
                    set_error.set(Some(e.message));
                }
            }
            set_loading.set(false);
        });
    };
    
    // Initial fetch
    create_effect(move |_| {
        fetch_decks();
    });
    
    // Create deck handler
    let handle_create_deck = move |(name, description): (String, Option<String>)| {
        spawn_local(async move {
            let req = CreateDeckRequest {
                name,
                description,
                parent_id: None,
            };
            match api::create_deck(req).await {
                Ok(_) => {
                    set_show_create_modal.set(false);
                    fetch_decks();
                }
                Err(e) => {
                    set_error.set(Some(e.message));
                }
            }
        });
    };
    
    // Edit deck handler
    let handle_edit_deck = move |(name, description): (String, Option<String>)| {
        if let Some(deck) = edit_deck.get() {
            spawn_local(async move {
                let req = UpdateDeckRequest {
                    name: Some(name),
                    description,
                };
                match api::update_deck(deck.deck.id, req).await {
                    Ok(_) => {
                        set_edit_deck.set(None);
                        fetch_decks();
                    }
                    Err(e) => {
                        set_error.set(Some(e.message));
                    }
                }
            });
        }
    };
    
    // Delete deck handler
    let handle_delete_deck = move || {
        if let Some(id) = delete_deck_id.get() {
            spawn_local(async move {
                match api::delete_deck(id).await {
                    Ok(_) => {
                        set_delete_deck_id.set(None);
                        fetch_decks();
                    }
                    Err(e) => {
                        set_error.set(Some(e.message));
                    }
                }
            });
        }
    };
    
    view! {
        <div class="page home-page">
            <header class="page-header">
                <h1>"Your Decks"</h1>
                <button
                    class="btn btn-primary"
                    on:click=move |_| set_show_create_modal.set(true)
                >
                    "+ New Deck"
                </button>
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
                    <div class="deck-grid">
                        {move || decks.get().into_iter().map(|deck| {
                            let deck_for_edit = deck.clone();
                            let deck_id_for_delete = deck.deck.id;
                            view! {
                                <DeckCard
                                    deck=deck
                                    on_edit=move |_| set_edit_deck.set(Some(deck_for_edit.clone()))
                                    on_delete=move |_| set_delete_deck_id.set(Some(deck_id_for_delete))
                                />
                            }
                        }).collect_view()}
                    </div>
                </Show>
            </Show>
            
            // Create deck modal
            <DeckFormModal
                show=Signal::from(show_create_modal)
                is_edit=false
                on_submit=handle_create_deck
                on_cancel=move |_| set_show_create_modal.set(false)
            />
            
            // Edit deck modal
            <Show when=move || edit_deck.get().is_some()>
                {move || edit_deck.get().map(|deck| view! {
                    <DeckFormModal
                        show=Signal::derive(move || true)
                        initial_name=deck.deck.name.clone()
                        initial_description=deck.deck.description.clone().unwrap_or_default()
                        is_edit=true
                        on_submit=handle_edit_deck
                        on_cancel=move |_| set_edit_deck.set(None)
                    />
                })}
            </Show>
            
            // Delete confirmation
            <ConfirmDialog
                show=Signal::derive(move || delete_deck_id.get().is_some())
                title="Delete Deck"
                message="Are you sure you want to delete this deck? All cards will be permanently deleted.".to_string()
                on_confirm=move |_| handle_delete_deck()
                on_cancel=move |_| set_delete_deck_id.set(None)
            />
        </div>
    }
}

