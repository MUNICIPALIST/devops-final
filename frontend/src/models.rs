//! Shared data models for the TITO frontend
//! These mirror the backend models for API communication

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ============================================================================
// User & Auth Models
// ============================================================================

/// User response (without password)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct User {
    pub id: Uuid,
    pub username: String,
    pub email: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// Login request
#[derive(Debug, Clone, Serialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

/// Register request
#[derive(Debug, Clone, Serialize)]
pub struct RegisterRequest {
    pub username: String,
    pub password: String,
    pub email: Option<String>,
}

/// Login/Register response with JWT token
#[derive(Debug, Clone, Deserialize)]
pub struct AuthResponse {
    pub token: String,
    pub user: User,
}

// ============================================================================
// Core Models
// ============================================================================

/// Deck model - represents a collection of flashcards
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Deck {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub parent_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Flashcard model
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Card {
    pub id: Uuid,
    pub deck_id: Uuid,
    pub front: String,
    pub back: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Card review data for spaced repetition
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CardReview {
    pub id: Uuid,
    pub card_id: Uuid,
    pub ease_factor: f32,
    pub interval_days: i32,
    pub repetitions: i32,
    pub next_review_at: DateTime<Utc>,
    pub last_reviewed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Daily study statistics
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StudyStats {
    pub id: Uuid,
    pub user_id: Uuid,
    pub study_date: NaiveDate,
    pub cards_studied: i32,
    pub cards_new: i32,
    pub cards_reviewed: i32,
    pub correct_count: i32,
    pub incorrect_count: i32,
    pub study_time_seconds: i32,
    pub created_at: DateTime<Utc>,
}

/// User settings
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Settings {
    pub id: Uuid,
    pub user_id: Uuid,
    pub new_cards_per_day: i32,
    pub max_reviews_per_day: i32,
    pub learn_ahead_minutes: i32,
    pub show_timer: bool,
    pub theme: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            new_cards_per_day: 20,
            max_reviews_per_day: 100,
            learn_ahead_minutes: 20,
            show_timer: true,
            theme: "dark".to_string(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }
}

// ============================================================================
// API Request Models
// ============================================================================

#[derive(Debug, Clone, Serialize)]
pub struct CreateDeckRequest {
    pub name: String,
    pub description: Option<String>,
    pub parent_id: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdateDeckRequest {
    pub name: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CreateCardRequest {
    pub deck_id: Uuid,
    pub front: String,
    pub back: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdateCardRequest {
    pub front: Option<String>,
    pub back: Option<String>,
    pub deck_id: Option<Uuid>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ReviewRating {
    Again,
    Hard,
    Good,
    Easy,
}

impl ReviewRating {
    pub fn label(&self) -> &'static str {
        match self {
            ReviewRating::Again => "Again",
            ReviewRating::Hard => "Hard",
            ReviewRating::Good => "Good",
            ReviewRating::Easy => "Easy",
        }
    }
    
    pub fn color_class(&self) -> &'static str {
        match self {
            ReviewRating::Again => "btn-again",
            ReviewRating::Hard => "btn-hard",
            ReviewRating::Good => "btn-good",
            ReviewRating::Easy => "btn-easy",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct SubmitReviewRequest {
    pub card_id: Uuid,
    pub rating: ReviewRating,
    pub study_time_ms: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdateSettingsRequest {
    pub new_cards_per_day: Option<i32>,
    pub max_reviews_per_day: Option<i32>,
    pub learn_ahead_minutes: Option<i32>,
    pub show_timer: Option<bool>,
    pub theme: Option<String>,
}

// ============================================================================
// Enriched Models
// ============================================================================

/// Card with review data for study session
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StudyCard {
    pub card: Card,
    pub review: CardReview,
    pub deck_name: String,
}

/// Deck with statistics
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DeckWithStats {
    pub deck: Deck,
    pub total_cards: i64,
    pub new_cards: i64,
    pub due_cards: i64,
}

/// Overall statistics
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OverallStats {
    pub total_cards: i64,
    pub total_decks: i64,
    pub cards_learned: i64,
    pub streak_days: i32,
    pub today_studied: i32,
    pub today_correct: i32,
    pub retention_rate: f64,
    pub recent_stats: Vec<StudyStats>,
}

impl Default for OverallStats {
    fn default() -> Self {
        Self {
            total_cards: 0,
            total_decks: 0,
            cards_learned: 0,
            streak_days: 0,
            today_studied: 0,
            today_correct: 0,
            retention_rate: 0.0,
            recent_stats: Vec::new(),
        }
    }
}

/// Study session data
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StudySession {
    pub cards_to_study: Vec<StudyCard>,
    pub new_count: i64,
    pub review_count: i64,
}

impl Default for StudySession {
    fn default() -> Self {
        Self {
            cards_to_study: Vec::new(),
            new_count: 0,
            review_count: 0,
        }
    }
}
