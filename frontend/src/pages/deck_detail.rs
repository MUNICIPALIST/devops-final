//! Deck detail page - View and manage cards in a deck

use leptos::*;
use leptos_router::*;
use uuid::Uuid;

use crate::api;
use crate::components::{CardForm, ConfirmDialog, Flashcard, Modal};
use crate::models::{Card, CreateCardRequest, Deck, UpdateCardRequest};

/// Deck detail page component
#[component]
pub fn DeckDetailPage() -> impl IntoView {
    let params = use_params_map();
    
    let (deck, set_deck) = create_signal(Option::<Deck>::None);
    let (cards, set_cards) = create_signal(Vec::<Card>::new());
    let (loading, set_loading) = create_signal(true);
    let (error, set_error) = create_signal(Option::<String>::None);
    
    // Modal states
    let (show_add_card, set_show_add_card) = create_signal(false);
    let (edit_card, set_edit_card) = create_signal(Option::<Card>::None);
    let (delete_card_id, set_delete_card_id) = create_signal(Option::<Uuid>::None);
    
    // Get deck ID from URL
    let deck_id = move || {
        params.with(|p| {
            p.get("id")
                .and_then(|id| Uuid::parse_str(id).ok())
        })
    };
    
    // Fetch deck and cards
    let fetch_data = move || {
        if let Some(id) = deck_id() {
            spawn_local(async move {
                set_loading.set(true);
                
                // Fetch deck info
                match api::get_deck(id).await {
                    Ok(d) => set_deck.set(Some(d)),
                    Err(e) => set_error.set(Some(e.message)),
                }
                
                // Fetch cards
                match api::get_cards(id).await {
                    Ok(c) => set_cards.set(c),
                    Err(e) => set_error.set(Some(e.message)),
                }
                
                set_loading.set(false);
            });
        }
    };
    
    // Initial fetch
    create_effect(move |_| {
        fetch_data();
    });
    
    // Add card handler
    let handle_add_card = move |(front, back): (String, String)| {
        if let Some(id) = deck_id() {
            spawn_local(async move {
                let req = CreateCardRequest {
                    deck_id: id,
                    front,
                    back,
                };
                match api::create_card(req).await {
                    Ok(_) => {
                        set_show_add_card.set(false);
                        fetch_data();
                    }
                    Err(e) => set_error.set(Some(e.message)),
                }
            });
        }
    };
    
    // Edit card handler
    let handle_edit_card = move |(front, back): (String, String)| {
        if let Some(card) = edit_card.get() {
            spawn_local(async move {
                let req = UpdateCardRequest {
                    front: Some(front),
                    back: Some(back),
                    deck_id: None,
                };
                match api::update_card(card.id, req).await {
                    Ok(_) => {
                        set_edit_card.set(None);
                        fetch_data();
                    }
                    Err(e) => set_error.set(Some(e.message)),
                }
            });
        }
    };
    
    // Delete card handler
    let handle_delete_card = move || {
        if let Some(id) = delete_card_id.get() {
            spawn_local(async move {
                match api::delete_card(id).await {
                    Ok(_) => {
                        set_delete_card_id.set(None);
                        fetch_data();
                    }
                    Err(e) => set_error.set(Some(e.message)),
                }
            });
        }
    };
    
    view! {
        <div class="page deck-detail-page">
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
                        <p>"Loading deck..."</p>
                    </div>
                }
            >
                {move || deck.get().map(|d| {
                    let deck_id_for_study = d.id;
                    view! {
                        <header class="page-header">
                            <div class="header-back">
                                <A href="/" class="btn btn-icon">"←"</A>
                                <div>
                                    <h1>{d.name.clone()}</h1>
                                    {d.description.clone().map(|desc| view! {
                                        <p class="deck-description">{desc}</p>
                                    })}
                                </div>
                            </div>
                            <div class="header-actions">
                                <button
                                    class="btn btn-secondary"
                                    on:click=move |_| set_show_add_card.set(true)
                                >
                                    "+ Add Card"
                                </button>
                                <A
                                    href=format!("/study?deck_id={}", deck_id_for_study)
                                    class="btn btn-primary"
                                >
                                    "Study"
                                </A>
                            </div>
                        </header>
                    }
                })}
                
                <div class="cards-section">
                    <div class="section-header">
                        <h2>"Cards ("{move || cards.get().len()}")"</h2>
                    </div>
                    
                    <Show
                        when=move || !cards.get().is_empty()
                        fallback=|| view! {
                            <div class="empty-state">
                                <div class="empty-icon">"📝"</div>
                                <h3>"No cards yet"</h3>
                                <p>"Add your first card to start learning!"</p>
                            </div>
                        }
                    >
                        <div class="cards-list">
                            {move || cards.get().into_iter().map(|card| {
                                let card_for_edit = card.clone();
                                let card_id_for_delete = card.id;
                                view! {
                                    <Flashcard
                                        card=card
                                        on_edit=move |_| set_edit_card.set(Some(card_for_edit.clone()))
                                        on_delete=move |_| set_delete_card_id.set(Some(card_id_for_delete))
                                    />
                                }
                            }).collect_view()}
                        </div>
                    </Show>
                </div>
            </Show>
            
            // Add card modal
            <Modal
                show=Signal::from(show_add_card)
                on_close=move |_| set_show_add_card.set(false)
            >
                <CardForm
                    on_submit=handle_add_card
                    on_cancel=move |_| set_show_add_card.set(false)
                />
            </Modal>
            
            // Edit card modal
            <Show when=move || edit_card.get().is_some()>
                {move || edit_card.get().map(|card| {
                    let card_clone = card.clone();
                    view! {
                        <Modal
                            show=Signal::derive(move || true)
                            on_close=move |_| set_edit_card.set(None)
                        >
                            <CardForm
                                card=card_clone.clone()
                                on_submit=handle_edit_card
                                on_cancel=move |_| set_edit_card.set(None)
                            />
                        </Modal>
                    }
                })}
            </Show>
            
            // Delete confirmation
            <ConfirmDialog
                show=Signal::derive(move || delete_card_id.get().is_some())
                title="Delete Card"
                message="Are you sure you want to delete this card?".to_string()
                on_confirm=move |_| handle_delete_card()
                on_cancel=move |_| set_delete_card_id.set(None)
            />
        </div>
    }
}

