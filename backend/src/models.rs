//! Data models for the TITO flashcard application

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

// ============================================================================
// User Models
// ============================================================================

/// User model - represents a registered user
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct User {
    pub id: Uuid,
    pub username: String,
    #[serde(skip_serializing)]
    pub password_hash: String,
    pub email: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// User without password hash for API responses
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserResponse {
    pub id: Uuid,
    pub username: String,
    pub email: Option<String>,
    pub created_at: DateTime<Utc>,
}

impl From<User> for UserResponse {
    fn from(user: User) -> Self {
        Self {
            id: user.id,
            username: user.username,
            email: user.email,
            created_at: user.created_at,
        }
    }
}

/// Registration request
#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub password: String,
    pub email: Option<String>,
}

/// Login request
#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

/// Login response with JWT token
#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub token: String,
    pub user: UserResponse,
}

// ============================================================================
// Database Models
// ============================================================================

/// Deck model - represents a collection of flashcards
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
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
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Card {
    pub id: Uuid,
    pub deck_id: Uuid,
    pub front: String,
    pub back: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Card review data for spaced repetition
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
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
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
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
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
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

// ============================================================================
// API Request/Response Models
// ============================================================================

/// Create deck request
#[derive(Debug, Deserialize)]
pub struct CreateDeckRequest {
    pub name: String,
    pub description: Option<String>,
    pub parent_id: Option<Uuid>,
}

/// Update deck request
#[derive(Debug, Deserialize)]
pub struct UpdateDeckRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub parent_id: Option<Uuid>,
}

/// Create card request
#[derive(Debug, Deserialize)]
pub struct CreateCardRequest {
    pub deck_id: Uuid,
    pub front: String,
    pub back: String,
}

/// Update card request
#[derive(Debug, Deserialize)]
pub struct UpdateCardRequest {
    pub front: Option<String>,
    pub back: Option<String>,
    pub deck_id: Option<Uuid>,
}

/// Review rating from user
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ReviewRating {
    Again,  // Complete blackout, wrong answer
    Hard,   // Significant difficulty
    Good,   // Correct with some hesitation
    Easy,   // Perfect recall
}

impl ReviewRating {
    /// Convert rating to quality score for SM-2 algorithm (0-5)
    pub fn to_quality(&self) -> i32 {
        match self {
            ReviewRating::Again => 0,
            ReviewRating::Hard => 2,
            ReviewRating::Good => 3,
            ReviewRating::Easy => 5,
        }
    }
}

/// Submit review request
#[derive(Debug, Deserialize)]
pub struct SubmitReviewRequest {
    pub card_id: Uuid,
    pub rating: ReviewRating,
    pub study_time_ms: Option<i64>,
}

/// Update settings request
#[derive(Debug, Deserialize)]
pub struct UpdateSettingsRequest {
    pub new_cards_per_day: Option<i32>,
    pub max_reviews_per_day: Option<i32>,
    pub learn_ahead_minutes: Option<i32>,
    pub show_timer: Option<bool>,
    pub theme: Option<String>,
}

// ============================================================================
// Combined/Enriched Models
// ============================================================================

/// Card with its review data for study session
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudyCard {
    pub card: Card,
    pub review: CardReview,
    pub deck_name: String,
}

/// Deck with card counts
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeckWithStats {
    pub deck: Deck,
    pub total_cards: i64,
    pub new_cards: i64,
    pub due_cards: i64,
}

/// Overall statistics response
#[derive(Debug, Clone, Serialize, Deserialize)]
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

/// Study session summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudySession {
    pub cards_to_study: Vec<StudyCard>,
    pub new_count: i64,
    pub review_count: i64,
}
