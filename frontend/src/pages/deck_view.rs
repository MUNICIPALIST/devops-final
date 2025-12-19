use leptos::*;
use leptos_router::*;

use crate::api;
use crate::components::card_form::CardForm;
use crate::components::header::Header;
use crate::components::modal::Modal;
use crate::models::{Card, CreateCard, DeckWithStats, UpdateCard};

#[component]
pub fn DeckView() -> impl IntoView {
    let params = use_params_map();
    let deck_id = move || {
        params
            .get()
            .get("id")
            .and_then(|id| id.parse::<i32>().ok())
            .unwrap_or(0)
    };

    let (deck, set_deck) = create_signal(Option::<DeckWithStats>::None);
    let (cards, set_cards) = create_signal(Vec::<Card>::new());
    let (loading, set_loading) = create_signal(true);
    let (error, set_error) = create_signal(Option::<String>::None);
    let (show_modal, set_show_modal) = create_signal(false);
    let (editing_card, set_editing_card) = create_signal(Option::<Card>::None);

    // Load deck and cards
    create_effect(move |_| {
        let id = deck_id();
        if id == 0 {
            return;
        }

        spawn_local(async move {
            set_loading.set(true);

            // Load deck info
            match api::get_deck(id).await {
                Ok(d) => set_deck.set(Some(d)),
                Err(e) => set_error.set(Some(e)),
            }

            // Load cards
            match api::get_cards(id).await {
                Ok(c) => set_cards.set(c),
                Err(e) => set_error.set(Some(e)),
            }

            set_loading.set(false);
        });
    });

    let open_create_modal = move |_| {
        set_editing_card.set(None);
        set_show_modal.set(true);
    };

    let open_edit_modal = move |card_id: i32| {
        if let Some(card) = cards.get().into_iter().find(|c| c.id == card_id) {
            set_editing_card.set(Some(card));
            set_show_modal.set(true);
        }
    };

    let close_modal = move |_| {
        set_show_modal.set(false);
        set_editing_card.set(None);
    };

    let handle_submit = move |(front, back): (String, String)| {
        let id = deck_id();
        spawn_local(async move {
            let result = if let Some(card) = editing_card.get() {
                api::update_card(
                    card.id,
                    &UpdateCard {
                        front: Some(front),
                        back: Some(back),
                        deck_id: None,
                    },
                )
                .await
            } else {
                api::create_card(&CreateCard {
                    deck_id: id,
                    front,
                    back,
                })
                .await
            };

            match result {
                Ok(_) => {
                    // Reload cards
                    if let Ok(c) = api::get_cards(id).await {
                        set_cards.set(c);
                    }
                    // Reload deck stats
                    if let Ok(d) = api::get_deck(id).await {
                        set_deck.set(Some(d));
                    }
                    set_show_modal.set(false);
                    set_editing_card.set(None);
                }
                Err(e) => set_error.set(Some(e)),
            }
        });
    };

    let handle_delete = move |card_id: i32| {
        let id = deck_id();
        spawn_local(async move {
            match api::delete_card(card_id).await {
                Ok(_) => {
                    set_cards.update(|c| c.retain(|card| card.id != card_id));
                    // Reload deck stats
                    if let Ok(d) = api::get_deck(id).await {
                        set_deck.set(Some(d));
                    }
                }
                Err(e) => set_error.set(Some(e)),
            }
        });
    };

    view! {
        <div class="page deck-view-page">
            <Header/>

            <div class="page-content">
                <div class="breadcrumb">
                    <A href="/" class="breadcrumb-link">"Decks"</A>
                    <span class="breadcrumb-separator">"/"</span>
                    <span class="breadcrumb-current">
                        {move || deck.get().map(|d| d.deck.name).unwrap_or_else(|| "Loading...".to_string())}
                    </span>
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
                            <p>"Loading cards..."</p>
                        </div>
                    }
                >
                    <Show when=move || deck.get().is_some()>
                        {move || {
                            let d = deck.get().unwrap();
                            view! {
                                <div class="deck-header">
                                    <div class="deck-info">
                                        <h1 class="deck-title">{d.deck.name}</h1>
                                        <Show when=move || d.deck.description.is_some()>
                                            <p class="deck-description">{d.deck.description.clone().unwrap_or_default()}</p>
                                        </Show>
                                    </div>
                                    <div class="deck-header-stats">
                                        <div class="stat-pill">
                                            <span class="stat-pill-value">{d.total_cards}</span>
                                            <span class="stat-pill-label">"Total"</span>
                                        </div>
                                        <div class="stat-pill stat-new">
                                            <span class="stat-pill-value">{d.new_cards}</span>
                                            <span class="stat-pill-label">"New"</span>
                                        </div>
                                        <div class="stat-pill stat-due">
                                            <span class="stat-pill-value">{d.due_cards}</span>
                                            <span class="stat-pill-label">"Due"</span>
                                        </div>
                                    </div>
                                </div>

                                <div class="deck-actions-bar">
                                    <A href=format!("/deck/{}/review", d.deck.id) class="btn btn-primary btn-large">
                                        "🎯 Start Studying"
                                    </A>
                                    <button class="btn btn-secondary" on:click=open_create_modal>
                                        "+ Add Card"
                                    </button>
                                </div>
                            }
                        }}
                    </Show>

                    <div class="cards-section">
                        <h2 class="section-title">"Cards"</h2>

                        <Show
                            when=move || !cards.get().is_empty()
                            fallback=|| view! {
                                <div class="empty-state">
                                    <div class="empty-icon">"🃏"</div>
                                    <h3>"No cards yet"</h3>
                                    <p>"Add your first card to this deck!"</p>
                                </div>
                            }
                        >
                            <div class="cards-list">
                                <For
                                    each=move || cards.get()
                                    key=|card| card.id
                                    children=move |card| {
                                        let card_id = card.id;
                                        let card_for_edit = card.clone();
                                        view! {
                                            <div class="card-item">
                                                <div class="card-item-content">
                                                    <div class="card-item-front">
                                                        <span class="card-label">"Q:"</span>
                                                        <span class="card-text">{card.front.clone()}</span>
                                                    </div>
                                                    <div class="card-item-back">
                                                        <span class="card-label">"A:"</span>
                                                        <span class="card-text">{card.back.clone()}</span>
                                                    </div>
                                                </div>
                                                <div class="card-item-meta">
                                                    <span class="card-meta-item">
                                                        "Interval: "{card.interval_days.unwrap_or(0)}" days"
                                                    </span>
                                                    <span class="card-meta-item">
                                                        "Reviews: "{card.repetitions.unwrap_or(0)}
                                                    </span>
                                                </div>
                                                <div class="card-item-actions">
                                                    <button
                                                        class="btn-icon"
                                                        title="Edit"
                                                        on:click=move |_| open_edit_modal(card_for_edit.id)
                                                    >
                                                        "✏️"
                                                    </button>
                                                    <button
                                                        class="btn-icon btn-danger"
                                                        title="Delete"
                                                        on:click=move |_| handle_delete(card_id)
                                                    >
                                                        "🗑️"
                                                    </button>
                                                </div>
                                            </div>
                                        }
                                    }
                                />
                            </div>
                        </Show>
                    </div>
                </Show>
            </div>

            <Modal
                show=show_modal.into()
                on_close=Callback::new(close_modal)
                title=move || {
                    if editing_card.get().is_some() {
                        "Edit Card".to_string()
                    } else {
                        "Add Card".to_string()
                    }
                }
            >
                <CardForm
                    card=editing_card.get()
                    on_submit=Callback::new(handle_submit)
                    on_cancel=Callback::new(close_modal)
                />
            </Modal>
        </div>
    }
}

