//! HTTP handlers for the TITO API

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    Extension,
    Json,
};
use serde::Deserialize;
use uuid::Uuid;

use crate::auth::{generate_token, verify_password, Claims};
use crate::db::Database;
use crate::models::*;

/// Application state shared across handlers
#[derive(Clone)]
pub struct AppState {
    pub db: Database,
}

// ============================================================================
// Authentication Handlers
// ============================================================================

/// Register a new user
pub async fn register(
    State(state): State<AppState>,
    Json(req): Json<RegisterRequest>,
) -> Result<(StatusCode, Json<LoginResponse>), (StatusCode, String)> {
    // Validate input
    if req.username.len() < 3 {
        return Err((StatusCode::BAD_REQUEST, "Username must be at least 3 characters".to_string()));
    }
    if req.password.len() < 6 {
        return Err((StatusCode::BAD_REQUEST, "Password must be at least 6 characters".to_string()));
    }

    // Check if username already exists
    let exists = state.db.username_exists(&req.username)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    if exists {
        return Err((StatusCode::CONFLICT, "Username already exists".to_string()));
    }

    // Create user
    let user = state.db.create_user(req)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    // Generate token
    let token = generate_token(user.id, &user.username)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok((StatusCode::CREATED, Json(LoginResponse {
        token,
        user: user.into(),
    })))
}

/// Login an existing user
pub async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, (StatusCode, String)> {
    // Find user
    let user = state.db.get_user_by_username(&req.username)
    .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::UNAUTHORIZED, "Invalid username or password".to_string()))?;

    // Verify password
    let valid = verify_password(&req.password, &user.password_hash)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    if !valid {
        return Err((StatusCode::UNAUTHORIZED, "Invalid username or password".to_string()));
    }

    // Generate token
    let token = generate_token(user.id, &user.username)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(LoginResponse {
        token,
        user: user.into(),
    }))
}

/// Get current user info
pub async fn get_me(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<UserResponse>, (StatusCode, String)> {
    let user = state.db.get_user_by_id(claims.sub)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "User not found".to_string()))?;

    Ok(Json(user.into()))
}

// ============================================================================
// Deck Handlers
// ============================================================================

/// Get all decks with statistics for the authenticated user
pub async fn get_decks(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<Vec<DeckWithStats>>, (StatusCode, String)> {
    state.db.get_decks_with_stats(claims.sub)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
}

/// Get a single deck
pub async fn get_deck(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<Uuid>,
) -> Result<Json<Deck>, (StatusCode, String)> {
    state.db.get_deck(id, claims.sub)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .map(Json)
        .ok_or((StatusCode::NOT_FOUND, "Deck not found".to_string()))
}

/// Create a new deck
pub async fn create_deck(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(req): Json<CreateDeckRequest>,
) -> Result<(StatusCode, Json<Deck>), (StatusCode, String)> {
    state.db.create_deck(claims.sub, req)
        .await
        .map(|deck| (StatusCode::CREATED, Json(deck)))
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
}

/// Update a deck
pub async fn update_deck(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateDeckRequest>,
) -> Result<Json<Deck>, (StatusCode, String)> {
    state.db.update_deck(id, claims.sub, req)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .map(Json)
        .ok_or((StatusCode::NOT_FOUND, "Deck not found".to_string()))
}

/// Delete a deck
pub async fn delete_deck(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, (StatusCode, String)> {
    let deleted = state.db.delete_deck(id, claims.sub)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    if deleted {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err((StatusCode::NOT_FOUND, "Deck not found".to_string()))
    }
}

// ============================================================================
// Card Handlers
// ============================================================================

/// Get all cards in a deck
pub async fn get_cards(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(deck_id): Path<Uuid>,
) -> Result<Json<Vec<Card>>, (StatusCode, String)> {
    state.db.get_cards_in_deck(deck_id, claims.sub)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
}

/// Get a single card
pub async fn get_card(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<Uuid>,
) -> Result<Json<Card>, (StatusCode, String)> {
    state.db.get_card(id, claims.sub)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .map(Json)
        .ok_or((StatusCode::NOT_FOUND, "Card not found".to_string()))
}

/// Create a new card
pub async fn create_card(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(req): Json<CreateCardRequest>,
) -> Result<(StatusCode, Json<Card>), (StatusCode, String)> {
    state.db.create_card(claims.sub, req)
        .await
        .map(|card| (StatusCode::CREATED, Json(card)))
        .map_err(|e| {
            if matches!(e, sqlx::Error::RowNotFound) {
                (StatusCode::NOT_FOUND, "Deck not found".to_string())
            } else {
                (StatusCode::INTERNAL_SERVER_ERROR, e.to_string())
            }
        })
}

/// Update a card
pub async fn update_card(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateCardRequest>,
) -> Result<Json<Card>, (StatusCode, String)> {
    state.db.update_card(id, claims.sub, req)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .map(Json)
        .ok_or((StatusCode::NOT_FOUND, "Card not found".to_string()))
}

/// Delete a card
pub async fn delete_card(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, (StatusCode, String)> {
    let deleted = state.db.delete_card(id, claims.sub)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    if deleted {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err((StatusCode::NOT_FOUND, "Card not found".to_string()))
    }
}

// ============================================================================
// Study Handlers
// ============================================================================

/// Query parameters for study session
#[derive(Debug, Deserialize)]
pub struct StudyQuery {
    pub deck_id: Option<Uuid>,
    /// If true, returns ALL cards for cramming (ignores schedule)
    pub cram: Option<bool>,
}

/// Get cards for a study session
pub async fn get_study_session(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Query(query): Query<StudyQuery>,
) -> Result<Json<StudySession>, (StatusCode, String)> {
    let cram_mode = query.cram.unwrap_or(false);
    state.db.get_study_session(claims.sub, query.deck_id, cram_mode)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
}

/// Submit a review for a card
pub async fn submit_review(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(req): Json<SubmitReviewRequest>,
) -> Result<Json<CardReview>, (StatusCode, String)> {
    state.db.submit_review(claims.sub, req)
        .await
        .map(Json)
        .map_err(|e| {
            if matches!(e, sqlx::Error::RowNotFound) {
                (StatusCode::NOT_FOUND, "Card not found".to_string())
            } else {
                (StatusCode::INTERNAL_SERVER_ERROR, e.to_string())
            }
        })
}

// ============================================================================
// Statistics Handlers
// ============================================================================

/// Get overall statistics
pub async fn get_stats(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<OverallStats>, (StatusCode, String)> {
    state.db.get_overall_stats(claims.sub)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
}

// ============================================================================
// Settings Handlers
// ============================================================================

/// Get user settings
pub async fn get_settings(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<Settings>, (StatusCode, String)> {
    state.db.get_settings(claims.sub)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
}

/// Update user settings
pub async fn update_settings(
    State(state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(req): Json<UpdateSettingsRequest>,
) -> Result<Json<Settings>, (StatusCode, String)> {
    state.db.update_settings(claims.sub, req)
    .await
        .map(Json)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
}

// ============================================================================
// Health Check
// ============================================================================

/// Health check endpoint
pub async fn health_check() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "ok",
        "service": "tito-backend"
    }))
}
