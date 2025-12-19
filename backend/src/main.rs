//! TITO Backend - Flashcard Spaced Repetition API Server
//! 
//! This is the main entry point for the TITO backend service.
//! It sets up the Axum web server with all API routes.

mod auth;
mod db;
mod handlers;
mod models;
mod spaced_repetition;

use axum::{
    middleware,
    routing::{get, post, put},
    Router,
};
use handlers::AppState;
use std::net::SocketAddr;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing/logging
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "tito_backend=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Load environment variables
    dotenvy::dotenv().ok();

    // Database connection
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://tito:tito_secret@localhost:5433/tito_db".to_string());

    tracing::info!("Connecting to database...");
    let db = db::Database::new(&database_url).await?;
    tracing::info!("Database connected successfully");

    // Create application state
    let state = AppState { db };

    // CORS configuration - allow frontend
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // Public routes (no authentication required)
    let public_routes = Router::new()
        .route("/health", get(handlers::health_check))
        .route("/api/auth/register", post(handlers::register))
        .route("/api/auth/login", post(handlers::login));

    // Protected routes (authentication required)
    let protected_routes = Router::new()
        // User profile
        .route("/api/auth/me", get(handlers::get_me))
        // Deck routes
        .route("/api/decks", get(handlers::get_decks).post(handlers::create_deck))
        .route(
            "/api/decks/:id",
            get(handlers::get_deck)
                .put(handlers::update_deck)
                .delete(handlers::delete_deck),
        )
        // Card routes
        .route("/api/decks/:deck_id/cards", get(handlers::get_cards))
        .route("/api/cards", post(handlers::create_card))
        .route(
            "/api/cards/:id",
            get(handlers::get_card)
                .put(handlers::update_card)
                .delete(handlers::delete_card),
        )
        // Study routes
        .route("/api/study", get(handlers::get_study_session))
        .route("/api/review", post(handlers::submit_review))
        // Statistics
        .route("/api/stats", get(handlers::get_stats))
        // Settings
        .route(
            "/api/settings",
            get(handlers::get_settings).put(handlers::update_settings),
        )
        .layer(middleware::from_fn_with_state(
            state.clone(),
            auth::auth_middleware,
        ));

    // Combine routes
    let app = Router::new()
        .merge(public_routes)
        .merge(protected_routes)
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    // Start server
    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    tracing::info!("🚀 TITO Backend listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
