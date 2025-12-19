//! Deck card component for displaying deck information

use leptos::*;
use leptos_router::*;

use crate::models::DeckWithStats;

/// Deck card displaying deck info and stats
#[component]
pub fn DeckCard(
    deck: DeckWithStats,
    #[prop(into)] on_edit: Callback<()>,
    #[prop(into)] on_delete: Callback<()>,
) -> impl IntoView {
    let deck_id = deck.deck.id;
    let name = deck.deck.name.clone();
    let description = deck.deck.description.clone();
    let total = deck.total_cards;
    let new_cards = deck.new_cards;
    let due = deck.due_cards;
    
    view! {
        <div class="deck-card">
            <div class="deck-header">
                <h3 class="deck-name">{name}</h3>
                <div class="deck-actions">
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
            
            {description.map(|d| view! {
                <p class="deck-description">{d}</p>
            })}
            
            <div class="deck-stats">
                <div class="stat">
                    <span class="stat-value">{total}</span>
                    <span class="stat-label">"Total"</span>
                </div>
                <div class="stat stat-new">
                    <span class="stat-value">{new_cards}</span>
                    <span class="stat-label">"New"</span>
                </div>
                <div class="stat stat-due">
                    <span class="stat-value">{due}</span>
                    <span class="stat-label">"Due"</span>
                </div>
            </div>
            
            <div class="deck-footer">
                <A
                    href=format!("/deck/{}", deck_id)
                    class="btn btn-secondary"
                >
                    "View Cards"
                </A>
                <A
                    href=format!("/study?deck_id={}", deck_id)
                    class="btn btn-primary"
                >
                    "Study Now"
                </A>
            </div>
        </div>
    }
}
