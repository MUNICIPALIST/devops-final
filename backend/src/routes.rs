use actix_web::web;

use crate::handlers;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api")
            // Deck routes
            .route("/decks", web::get().to(handlers::get_decks))
            .route("/decks", web::post().to(handlers::create_deck))
            .route("/decks/{id}", web::get().to(handlers::get_deck))
            .route("/decks/{id}", web::put().to(handlers::update_deck))
            .route("/decks/{id}", web::delete().to(handlers::delete_deck))
            // Card routes
            .route("/decks/{id}/cards", web::get().to(handlers::get_cards))
            .route("/decks/{id}/due", web::get().to(handlers::get_due_cards))
            .route("/cards", web::post().to(handlers::create_card))
            .route("/cards/{id}", web::get().to(handlers::get_card))
            .route("/cards/{id}", web::put().to(handlers::update_card))
            .route("/cards/{id}", web::delete().to(handlers::delete_card))
            .route("/cards/{id}/review", web::post().to(handlers::review_card))
            // Settings routes
            .route("/settings", web::get().to(handlers::get_settings))
            .route("/settings", web::put().to(handlers::update_settings))
            // Statistics routes
            .route("/stats", web::get().to(handlers::get_stats)),
    );
}

