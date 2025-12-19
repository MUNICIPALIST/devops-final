//! Database operations for TITO flashcard application

use chrono::{NaiveDate, Utc};
use sqlx::{postgres::PgPoolOptions, PgPool, Row};
use uuid::Uuid;

use crate::auth::hash_password;
use crate::models::*;
use crate::spaced_repetition::{calculate_sm2, initial_review_state};

/// Database connection wrapper
#[derive(Clone)]
pub struct Database {
    pool: PgPool,
}

impl Database {
    /// Create a new database connection
    pub async fn new(database_url: &str) -> Result<Self, sqlx::Error> {
        let pool = PgPoolOptions::new()
            .max_connections(10)
            .connect(database_url)
            .await?;
        
        Ok(Self { pool })
    }

    // ========================================================================
    // User Operations
    // ========================================================================

    /// Create a new user
    pub async fn create_user(&self, req: RegisterRequest) -> Result<User, sqlx::Error> {
        let password_hash = hash_password(&req.password)
            .map_err(|e| sqlx::Error::Protocol(e.to_string()))?;

        let user = sqlx::query_as::<_, User>(
            r#"
            INSERT INTO users (username, password_hash, email)
            VALUES ($1, $2, $3)
            RETURNING *
            "#
        )
        .bind(&req.username)
        .bind(&password_hash)
        .bind(&req.email)
        .fetch_one(&self.pool)
        .await?;

        // Create default settings for the new user
        self.create_default_settings(user.id).await?;

        Ok(user)
    }

    /// Get user by username
    pub async fn get_user_by_username(&self, username: &str) -> Result<Option<User>, sqlx::Error> {
        sqlx::query_as::<_, User>("SELECT * FROM users WHERE username = $1")
            .bind(username)
            .fetch_optional(&self.pool)
            .await
    }

    /// Get user by ID
    pub async fn get_user_by_id(&self, id: Uuid) -> Result<Option<User>, sqlx::Error> {
        sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.pool)
            .await
    }

    /// Check if username exists
    pub async fn username_exists(&self, username: &str) -> Result<bool, sqlx::Error> {
        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE username = $1")
            .bind(username)
            .fetch_one(&self.pool)
            .await?;
        Ok(count > 0)
    }

    /// Create default settings for a new user
    async fn create_default_settings(&self, user_id: Uuid) -> Result<Settings, sqlx::Error> {
        sqlx::query_as::<_, Settings>(
            r#"
            INSERT INTO settings (user_id)
            VALUES ($1)
            RETURNING *
            "#
        )
        .bind(user_id)
        .fetch_one(&self.pool)
        .await
    }

    // ========================================================================
    // Deck Operations (User-scoped)
    // ========================================================================

    /// Get all decks for a user
    pub async fn get_all_decks(&self, user_id: Uuid) -> Result<Vec<Deck>, sqlx::Error> {
        sqlx::query_as::<_, Deck>("SELECT * FROM decks WHERE user_id = $1 ORDER BY name")
            .bind(user_id)
            .fetch_all(&self.pool)
            .await
    }

    /// Get decks with statistics for a user
    pub async fn get_decks_with_stats(&self, user_id: Uuid) -> Result<Vec<DeckWithStats>, sqlx::Error> {
        let decks = self.get_all_decks(user_id).await?;
        let mut result = Vec::new();
        
        for deck in decks {
            let total_cards: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM cards WHERE deck_id = $1"
            )
            .bind(&deck.id)
            .fetch_one(&self.pool)
            .await?;
            
            let new_cards: i64 = sqlx::query_scalar(
                r#"
                SELECT COUNT(*) FROM cards c
                LEFT JOIN card_reviews cr ON c.id = cr.card_id
                WHERE c.deck_id = $1 AND cr.id IS NULL
                "#
            )
            .bind(&deck.id)
            .fetch_one(&self.pool)
            .await?;
            
            let due_cards: i64 = sqlx::query_scalar(
                r#"
                SELECT COUNT(*) FROM cards c
                JOIN card_reviews cr ON c.id = cr.card_id
                WHERE c.deck_id = $1 AND cr.next_review_at <= NOW()
                "#
            )
            .bind(&deck.id)
            .fetch_one(&self.pool)
            .await?;
            
            result.push(DeckWithStats {
                deck,
                total_cards,
                new_cards,
                due_cards,
            });
        }
        
        Ok(result)
    }

    /// Get a deck by ID (verifies user ownership)
    pub async fn get_deck(&self, id: Uuid, user_id: Uuid) -> Result<Option<Deck>, sqlx::Error> {
        sqlx::query_as::<_, Deck>("SELECT * FROM decks WHERE id = $1 AND user_id = $2")
            .bind(id)
            .bind(user_id)
            .fetch_optional(&self.pool)
            .await
    }

    /// Create a new deck for a user
    pub async fn create_deck(&self, user_id: Uuid, req: CreateDeckRequest) -> Result<Deck, sqlx::Error> {
        sqlx::query_as::<_, Deck>(
            r#"
            INSERT INTO decks (user_id, name, description, parent_id)
            VALUES ($1, $2, $3, $4)
            RETURNING *
            "#
        )
        .bind(user_id)
        .bind(&req.name)
        .bind(&req.description)
        .bind(&req.parent_id)
        .fetch_one(&self.pool)
        .await
    }

    /// Update a deck (verifies user ownership)
    pub async fn update_deck(&self, id: Uuid, user_id: Uuid, req: UpdateDeckRequest) -> Result<Option<Deck>, sqlx::Error> {
        sqlx::query_as::<_, Deck>(
            r#"
            UPDATE decks
            SET name = COALESCE($3, name),
                description = COALESCE($4, description),
                parent_id = COALESCE($5, parent_id)
            WHERE id = $1 AND user_id = $2
            RETURNING *
            "#
        )
        .bind(id)
        .bind(user_id)
        .bind(&req.name)
        .bind(&req.description)
        .bind(&req.parent_id)
        .fetch_optional(&self.pool)
        .await
    }

    /// Delete a deck (verifies user ownership)
    pub async fn delete_deck(&self, id: Uuid, user_id: Uuid) -> Result<bool, sqlx::Error> {
        let result = sqlx::query("DELETE FROM decks WHERE id = $1 AND user_id = $2")
            .bind(id)
            .bind(user_id)
            .execute(&self.pool)
            .await?;
        
        Ok(result.rows_affected() > 0)
    }

    // ========================================================================
    // Card Operations (User-scoped through deck ownership)
    // ========================================================================

    /// Get all cards in a deck (verifies user ownership through deck)
    pub async fn get_cards_in_deck(&self, deck_id: Uuid, user_id: Uuid) -> Result<Vec<Card>, sqlx::Error> {
        sqlx::query_as::<_, Card>(
            r#"
            SELECT c.* FROM cards c
            JOIN decks d ON c.deck_id = d.id
            WHERE c.deck_id = $1 AND d.user_id = $2
            ORDER BY c.created_at
            "#
        )
        .bind(deck_id)
        .bind(user_id)
        .fetch_all(&self.pool)
        .await
    }

    /// Get a card by ID (verifies user ownership through deck)
    pub async fn get_card(&self, id: Uuid, user_id: Uuid) -> Result<Option<Card>, sqlx::Error> {
        sqlx::query_as::<_, Card>(
            r#"
            SELECT c.* FROM cards c
            JOIN decks d ON c.deck_id = d.id
            WHERE c.id = $1 AND d.user_id = $2
            "#
        )
        .bind(id)
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await
    }

    /// Create a new card (verifies deck ownership)
    pub async fn create_card(&self, user_id: Uuid, req: CreateCardRequest) -> Result<Card, sqlx::Error> {
        // Verify deck ownership first
        let deck = self.get_deck(req.deck_id, user_id).await?;
        if deck.is_none() {
            return Err(sqlx::Error::RowNotFound);
        }

        sqlx::query_as::<_, Card>(
            r#"
            INSERT INTO cards (deck_id, front, back)
            VALUES ($1, $2, $3)
            RETURNING *
            "#
        )
        .bind(&req.deck_id)
        .bind(&req.front)
        .bind(&req.back)
        .fetch_one(&self.pool)
        .await
    }

    /// Update a card (verifies user ownership through deck)
    pub async fn update_card(&self, id: Uuid, user_id: Uuid, req: UpdateCardRequest) -> Result<Option<Card>, sqlx::Error> {
        // Verify card ownership
        let existing = self.get_card(id, user_id).await?;
        if existing.is_none() {
            return Ok(None);
        }

        // If changing deck, verify new deck ownership
        if let Some(new_deck_id) = req.deck_id {
            let deck = self.get_deck(new_deck_id, user_id).await?;
            if deck.is_none() {
                return Err(sqlx::Error::RowNotFound);
            }
        }

        sqlx::query_as::<_, Card>(
            r#"
            UPDATE cards
            SET front = COALESCE($2, front),
                back = COALESCE($3, back),
                deck_id = COALESCE($4, deck_id)
            WHERE id = $1
            RETURNING *
            "#
        )
        .bind(id)
        .bind(&req.front)
        .bind(&req.back)
        .bind(&req.deck_id)
        .fetch_optional(&self.pool)
        .await
    }

    /// Delete a card (verifies user ownership through deck)
    pub async fn delete_card(&self, id: Uuid, user_id: Uuid) -> Result<bool, sqlx::Error> {
        let result = sqlx::query(
            r#"
            DELETE FROM cards c
            USING decks d
            WHERE c.deck_id = d.id AND c.id = $1 AND d.user_id = $2
            "#
        )
        .bind(id)
        .bind(user_id)
        .execute(&self.pool)
        .await?;
        
        Ok(result.rows_affected() > 0)
    }

    // ========================================================================
    // Study & Review Operations (User-scoped)
    // ========================================================================

    /// Get cards due for study for a user
    pub async fn get_study_session(&self, user_id: Uuid, deck_id: Option<Uuid>, cram_mode: bool) -> Result<StudySession, sqlx::Error> {
        // In cram mode, return ALL cards shuffled
        if cram_mode {
            return self.get_cram_session(user_id, deck_id).await;
        }
        
        let settings = self.get_settings(user_id).await?;
        
        // Get new cards (no review record yet)
        let new_cards_query = match deck_id {
            Some(did) => sqlx::query(
                r#"
                SELECT c.*, d.name as deck_name
                FROM cards c
                JOIN decks d ON c.deck_id = d.id
                LEFT JOIN card_reviews cr ON c.id = cr.card_id
                WHERE c.deck_id = $1 AND d.user_id = $2 AND cr.id IS NULL
                ORDER BY c.created_at
                LIMIT $3
                "#
            )
            .bind(did)
            .bind(user_id)
            .bind(settings.new_cards_per_day),
            None => sqlx::query(
                r#"
                SELECT c.*, d.name as deck_name
                FROM cards c
                JOIN decks d ON c.deck_id = d.id
                LEFT JOIN card_reviews cr ON c.id = cr.card_id
                WHERE d.user_id = $1 AND cr.id IS NULL
                ORDER BY c.created_at
                LIMIT $2
                "#
            )
            .bind(user_id)
            .bind(settings.new_cards_per_day),
        };
        
        let new_rows = new_cards_query.fetch_all(&self.pool).await?;
        
        // Get due cards
        let due_cards_query = match deck_id {
            Some(did) => sqlx::query(
                r#"
                SELECT c.*, cr.*, d.name as deck_name
                FROM cards c
                JOIN card_reviews cr ON c.id = cr.card_id
                JOIN decks d ON c.deck_id = d.id
                WHERE c.deck_id = $1 AND d.user_id = $2 AND cr.next_review_at <= NOW()
                ORDER BY cr.next_review_at
                LIMIT $3
                "#
            )
            .bind(did)
            .bind(user_id)
            .bind(settings.max_reviews_per_day),
            None => sqlx::query(
                r#"
                SELECT c.*, cr.*, d.name as deck_name
                FROM cards c
                JOIN card_reviews cr ON c.id = cr.card_id
                JOIN decks d ON c.deck_id = d.id
                WHERE d.user_id = $1 AND cr.next_review_at <= NOW()
                ORDER BY cr.next_review_at
                LIMIT $2
                "#
            )
            .bind(user_id)
            .bind(settings.max_reviews_per_day),
        };
        
        let due_rows = due_cards_query.fetch_all(&self.pool).await?;
        
        // Build study cards
        let mut cards_to_study = Vec::new();
        
        // Add new cards with initial review state
        for row in new_rows {
            let card = Card {
                id: row.get("id"),
                deck_id: row.get("deck_id"),
                front: row.get("front"),
                back: row.get("back"),
                created_at: row.get("created_at"),
                updated_at: row.get("updated_at"),
            };
            
            let initial = initial_review_state();
            let review = CardReview {
                id: Uuid::new_v4(),
                card_id: card.id,
                ease_factor: initial.ease_factor,
                interval_days: initial.interval_days,
                repetitions: initial.repetitions,
                next_review_at: initial.next_review_at,
                last_reviewed_at: None,
                created_at: Utc::now(),
                updated_at: Utc::now(),
            };
            
            cards_to_study.push(StudyCard {
                card,
                review,
                deck_name: row.get("deck_name"),
            });
        }
        
        let new_count = cards_to_study.len() as i64;
        
        // Add due cards
        for row in &due_rows {
            let card = Card {
                id: row.get("id"),
                deck_id: row.get("deck_id"),
                front: row.get("front"),
                back: row.get("back"),
                created_at: row.get("created_at"),
                updated_at: row.get("updated_at"),
            };
            
            let review_id: Uuid = row.try_get(6).unwrap_or_else(|_| Uuid::new_v4());
            
            let review = CardReview {
                id: review_id,
                card_id: card.id,
                ease_factor: row.try_get(8).unwrap_or(2.5),
                interval_days: row.try_get(9).unwrap_or(0),
                repetitions: row.try_get(10).unwrap_or(0),
                next_review_at: row.try_get(11).unwrap_or_else(|_| Utc::now()),
                last_reviewed_at: row.try_get(12).ok(),
                created_at: row.try_get(13).unwrap_or_else(|_| Utc::now()),
                updated_at: row.try_get(14).unwrap_or_else(|_| Utc::now()),
            };
            
            cards_to_study.push(StudyCard {
                card,
                review,
                deck_name: row.get("deck_name"),
            });
        }
        
        let review_count = due_rows.len() as i64;
        
        Ok(StudySession {
            cards_to_study,
            new_count,
            review_count,
        })
    }

    /// Get ALL cards for cram/exam mode (ignores schedule)
    async fn get_cram_session(&self, user_id: Uuid, deck_id: Option<Uuid>) -> Result<StudySession, sqlx::Error> {
        let query = match deck_id {
            Some(did) => sqlx::query(
                r#"
                SELECT c.*, d.name as deck_name,
                       cr.id as review_id, cr.ease_factor, cr.interval_days, 
                       cr.repetitions, cr.next_review_at, cr.last_reviewed_at,
                       cr.created_at as review_created_at, cr.updated_at as review_updated_at
                FROM cards c
                JOIN decks d ON c.deck_id = d.id
                LEFT JOIN card_reviews cr ON c.id = cr.card_id
                WHERE c.deck_id = $1 AND d.user_id = $2
                ORDER BY RANDOM()
                "#
            )
            .bind(did)
            .bind(user_id),
            None => sqlx::query(
                r#"
                SELECT c.*, d.name as deck_name,
                       cr.id as review_id, cr.ease_factor, cr.interval_days, 
                       cr.repetitions, cr.next_review_at, cr.last_reviewed_at,
                       cr.created_at as review_created_at, cr.updated_at as review_updated_at
                FROM cards c
                JOIN decks d ON c.deck_id = d.id
                LEFT JOIN card_reviews cr ON c.id = cr.card_id
                WHERE d.user_id = $1
                ORDER BY RANDOM()
                "#
            )
            .bind(user_id),
        };
        
        let rows = query.fetch_all(&self.pool).await?;
        
        let mut cards_to_study = Vec::new();
        
        for row in rows {
            let card = Card {
                id: row.get("id"),
                deck_id: row.get("deck_id"),
                front: row.get("front"),
                back: row.get("back"),
                created_at: row.get("created_at"),
                updated_at: row.get("updated_at"),
            };
            
            let review_id: Option<Uuid> = row.try_get("review_id").ok();
            let review = match review_id {
                Some(rid) => CardReview {
                    id: rid,
                    card_id: card.id,
                    ease_factor: row.try_get("ease_factor").unwrap_or(2.5),
                    interval_days: row.try_get("interval_days").unwrap_or(0),
                    repetitions: row.try_get("repetitions").unwrap_or(0),
                    next_review_at: row.try_get("next_review_at").unwrap_or_else(|_| Utc::now()),
                    last_reviewed_at: row.try_get("last_reviewed_at").ok(),
                    created_at: row.try_get("review_created_at").unwrap_or_else(|_| Utc::now()),
                    updated_at: row.try_get("review_updated_at").unwrap_or_else(|_| Utc::now()),
                },
                None => {
                    let initial = initial_review_state();
                    CardReview {
                        id: Uuid::new_v4(),
                        card_id: card.id,
                        ease_factor: initial.ease_factor,
                        interval_days: initial.interval_days,
                        repetitions: initial.repetitions,
                        next_review_at: initial.next_review_at,
                        last_reviewed_at: None,
                        created_at: Utc::now(),
                        updated_at: Utc::now(),
                    }
                }
            };
            
            cards_to_study.push(StudyCard {
                card,
                review,
                deck_name: row.get("deck_name"),
            });
        }
        
        let total = cards_to_study.len() as i64;
        
        Ok(StudySession {
            cards_to_study,
            new_count: total,
            review_count: 0,
        })
    }

    /// Submit a review for a card (verifies user ownership)
    pub async fn submit_review(&self, user_id: Uuid, req: SubmitReviewRequest) -> Result<CardReview, sqlx::Error> {
        // Verify card ownership
        let card = self.get_card(req.card_id, user_id).await?;
        if card.is_none() {
            return Err(sqlx::Error::RowNotFound);
        }

        // Get current review state or create initial
        let current = sqlx::query_as::<_, CardReview>(
            "SELECT * FROM card_reviews WHERE card_id = $1"
        )
        .bind(&req.card_id)
        .fetch_optional(&self.pool)
        .await?;
        
        let (repetitions, ease_factor, interval_days) = match &current {
            Some(r) => (r.repetitions, r.ease_factor, r.interval_days),
            None => (0, 2.5, 0),
        };
        
        // Calculate new review state using SM-2
        let result = calculate_sm2(
            req.rating.to_quality(),
            repetitions,
            ease_factor,
            interval_days,
        );
        
        // Upsert review record
        let review = sqlx::query_as::<_, CardReview>(
            r#"
            INSERT INTO card_reviews (card_id, ease_factor, interval_days, repetitions, next_review_at, last_reviewed_at)
            VALUES ($1, $2, $3, $4, $5, NOW())
            ON CONFLICT (card_id)
            DO UPDATE SET
                ease_factor = $2,
                interval_days = $3,
                repetitions = $4,
                next_review_at = $5,
                last_reviewed_at = NOW()
            RETURNING *
            "#
        )
        .bind(&req.card_id)
        .bind(result.ease_factor)
        .bind(result.interval_days)
        .bind(result.repetitions)
        .bind(result.next_review_at)
        .fetch_one(&self.pool)
        .await?;
        
        // Update daily stats for this user
        let is_correct = req.rating != ReviewRating::Again;
        let is_new = current.is_none();
        
        sqlx::query(
            r#"
            INSERT INTO study_stats (user_id, study_date, cards_studied, cards_new, cards_reviewed, correct_count, incorrect_count, study_time_seconds)
            VALUES ($1, CURRENT_DATE, 1, $2, $3, $4, $5, $6)
            ON CONFLICT (user_id, study_date)
            DO UPDATE SET
                cards_studied = study_stats.cards_studied + 1,
                cards_new = study_stats.cards_new + $2,
                cards_reviewed = study_stats.cards_reviewed + $3,
                correct_count = study_stats.correct_count + $4,
                incorrect_count = study_stats.incorrect_count + $5,
                study_time_seconds = study_stats.study_time_seconds + $6
            "#
        )
        .bind(user_id)
        .bind(if is_new { 1 } else { 0 })
        .bind(if is_new { 0 } else { 1 })
        .bind(if is_correct { 1 } else { 0 })
        .bind(if is_correct { 0 } else { 1 })
        .bind(req.study_time_ms.map(|ms| (ms / 1000) as i32).unwrap_or(0))
        .execute(&self.pool)
        .await?;
        
        Ok(review)
    }

    // ========================================================================
    // Statistics Operations (User-scoped)
    // ========================================================================

    /// Get overall statistics for a user
    pub async fn get_overall_stats(&self, user_id: Uuid) -> Result<OverallStats, sqlx::Error> {
        let total_cards: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM cards c JOIN decks d ON c.deck_id = d.id WHERE d.user_id = $1"
        )
        .bind(user_id)
        .fetch_one(&self.pool)
        .await?;
        
        let total_decks: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM decks WHERE user_id = $1"
        )
        .bind(user_id)
        .fetch_one(&self.pool)
        .await?;
        
        let cards_learned: i64 = sqlx::query_scalar(
            r#"
            SELECT COUNT(*) FROM card_reviews cr
            JOIN cards c ON cr.card_id = c.id
            JOIN decks d ON c.deck_id = d.id
            WHERE d.user_id = $1 AND cr.repetitions > 0
            "#
        )
        .bind(user_id)
        .fetch_one(&self.pool)
        .await?;
        
        // Calculate streak
        let streak_days = self.calculate_streak(user_id).await?;
        
        // Today's stats
        let today_stats: Option<StudyStats> = sqlx::query_as(
            "SELECT * FROM study_stats WHERE user_id = $1 AND study_date = CURRENT_DATE"
        )
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await?;
        
        let (today_studied, today_correct) = match today_stats {
            Some(s) => (s.cards_studied, s.correct_count),
            None => (0, 0),
        };
        
        // Retention rate (last 30 days)
        let retention: Option<f64> = sqlx::query_scalar(
            r#"
            SELECT CASE 
                WHEN SUM(correct_count + incorrect_count) > 0 
                THEN SUM(correct_count)::float / SUM(correct_count + incorrect_count)::float * 100
                ELSE 0
            END
            FROM study_stats
            WHERE user_id = $1 AND study_date >= CURRENT_DATE - INTERVAL '30 days'
            "#
        )
        .bind(user_id)
        .fetch_one(&self.pool)
        .await?;
        
        // Recent stats (last 7 days)
        let recent_stats: Vec<StudyStats> = sqlx::query_as(
            "SELECT * FROM study_stats WHERE user_id = $1 AND study_date >= CURRENT_DATE - INTERVAL '7 days' ORDER BY study_date DESC"
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?;
        
        Ok(OverallStats {
            total_cards,
            total_decks,
            cards_learned,
            streak_days,
            today_studied,
            today_correct,
            retention_rate: retention.unwrap_or(0.0),
            recent_stats,
        })
    }

    /// Calculate current study streak for a user
    async fn calculate_streak(&self, user_id: Uuid) -> Result<i32, sqlx::Error> {
        let dates: Vec<NaiveDate> = sqlx::query_scalar(
            r#"
            SELECT study_date FROM study_stats
            WHERE user_id = $1 AND cards_studied > 0
            ORDER BY study_date DESC
            LIMIT 365
            "#
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?;
        
        if dates.is_empty() {
            return Ok(0);
        }
        
        let today = Utc::now().date_naive();
        let mut streak = 0;
        let mut expected_date = today;
        
        for date in dates {
            if date == expected_date || date == expected_date - chrono::Duration::days(1) {
                streak += 1;
                expected_date = date - chrono::Duration::days(1);
            } else if date < expected_date - chrono::Duration::days(1) {
                break;
            }
        }
        
        Ok(streak)
    }

    // ========================================================================
    // Settings Operations (User-scoped)
    // ========================================================================

    /// Get user settings
    pub async fn get_settings(&self, user_id: Uuid) -> Result<Settings, sqlx::Error> {
        sqlx::query_as::<_, Settings>("SELECT * FROM settings WHERE user_id = $1")
            .bind(user_id)
            .fetch_one(&self.pool)
            .await
    }

    /// Update user settings
    pub async fn update_settings(&self, user_id: Uuid, req: UpdateSettingsRequest) -> Result<Settings, sqlx::Error> {
        sqlx::query_as::<_, Settings>(
            r#"
            UPDATE settings
            SET new_cards_per_day = COALESCE($2, new_cards_per_day),
                max_reviews_per_day = COALESCE($3, max_reviews_per_day),
                learn_ahead_minutes = COALESCE($4, learn_ahead_minutes),
                show_timer = COALESCE($5, show_timer),
                theme = COALESCE($6, theme)
            WHERE user_id = $1
            RETURNING *
            "#
        )
        .bind(user_id)
        .bind(&req.new_cards_per_day)
        .bind(&req.max_reviews_per_day)
        .bind(&req.learn_ahead_minutes)
        .bind(&req.show_timer)
        .bind(&req.theme)
        .fetch_one(&self.pool)
        .await
    }
}
