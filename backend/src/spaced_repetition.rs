//! SM-2 Spaced Repetition Algorithm Implementation
//! 
//! The SM-2 algorithm was created by Piotr Wozniak and is the foundation
//! of modern spaced repetition systems like Anki.

use chrono::{DateTime, Duration, Utc};

/// Minimum ease factor to prevent intervals from becoming too short
const MIN_EASE_FACTOR: f32 = 1.3;

/// Default ease factor for new cards
const DEFAULT_EASE_FACTOR: f32 = 2.5;

/// Result of applying the SM-2 algorithm
#[derive(Debug, Clone)]
pub struct SM2Result {
    pub ease_factor: f32,
    pub interval_days: i32,
    pub repetitions: i32,
    pub next_review_at: DateTime<Utc>,
}

/// Calculate the next review using the SM-2 algorithm
///
/// # Arguments
/// * `quality` - Quality of response (0-5)
///   - 0: Complete blackout
///   - 1: Incorrect, but remembered upon seeing answer
///   - 2: Incorrect, but easy to recall
///   - 3: Correct with serious difficulty
///   - 4: Correct after hesitation
///   - 5: Perfect response
/// * `repetitions` - Number of successful repetitions in a row
/// * `ease_factor` - Current ease factor (default 2.5)
/// * `interval_days` - Current interval in days
///
/// # Returns
/// Updated SM2Result with new scheduling parameters
pub fn calculate_sm2(
    quality: i32,
    repetitions: i32,
    ease_factor: f32,
    interval_days: i32,
) -> SM2Result {
    // Quality must be 0-5
    let quality = quality.clamp(0, 5);
    
    // If quality < 3, card was incorrect - reset repetitions
    if quality < 3 {
        return SM2Result {
            ease_factor,
            interval_days: 1, // Review again tomorrow
            repetitions: 0,   // Reset repetition count
            next_review_at: Utc::now() + Duration::days(1),
        };
    }
    
    // Calculate new ease factor
    // EF' = EF + (0.1 - (5 - q) * (0.08 + (5 - q) * 0.02))
    let new_ease_factor = ease_factor 
        + (0.1 - (5.0 - quality as f32) * (0.08 + (5.0 - quality as f32) * 0.02));
    let new_ease_factor = new_ease_factor.max(MIN_EASE_FACTOR);
    
    // Calculate new interval
    let new_repetitions = repetitions + 1;
    let new_interval = match new_repetitions {
        1 => 1,  // First successful review: 1 day
        2 => 6,  // Second successful review: 6 days
        _ => {
            // Subsequent reviews: interval * ease_factor
            (interval_days as f32 * new_ease_factor).round() as i32
        }
    };
    
    // Cap interval at 365 days (1 year)
    let new_interval = new_interval.min(365);
    
    SM2Result {
        ease_factor: new_ease_factor,
        interval_days: new_interval,
        repetitions: new_repetitions,
        next_review_at: Utc::now() + Duration::days(new_interval as i64),
    }
}

/// Get initial review state for a new card
pub fn initial_review_state() -> SM2Result {
    SM2Result {
        ease_factor: DEFAULT_EASE_FACTOR,
        interval_days: 0,
        repetitions: 0,
        next_review_at: Utc::now(),
    }
}

/// Calculate the human-readable interval description
pub fn format_interval(days: i32) -> String {
    match days {
        0 => "Now".to_string(),
        1 => "1 day".to_string(),
        2..=6 => format!("{} days", days),
        7..=13 => "1 week".to_string(),
        14..=20 => "2 weeks".to_string(),
        21..=27 => "3 weeks".to_string(),
        28..=45 => "1 month".to_string(),
        46..=75 => "2 months".to_string(),
        76..=105 => "3 months".to_string(),
        106..=180 => format!("{} months", days / 30),
        _ => format!("{} months", days / 30),
    }
}

/// Estimate the next intervals for each rating option
pub fn preview_intervals(
    repetitions: i32,
    ease_factor: f32,
    interval_days: i32,
) -> (i32, i32, i32, i32) {
    let again = calculate_sm2(0, repetitions, ease_factor, interval_days);
    let hard = calculate_sm2(2, repetitions, ease_factor, interval_days);
    let good = calculate_sm2(3, repetitions, ease_factor, interval_days);
    let easy = calculate_sm2(5, repetitions, ease_factor, interval_days);
    
    (
        again.interval_days,
        hard.interval_days,
        good.interval_days,
        easy.interval_days,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_card_first_review() {
        let result = calculate_sm2(3, 0, 2.5, 0);
        assert_eq!(result.repetitions, 1);
        assert_eq!(result.interval_days, 1);
    }

    #[test]
    fn test_new_card_second_review() {
        let result = calculate_sm2(3, 1, 2.5, 1);
        assert_eq!(result.repetitions, 2);
        assert_eq!(result.interval_days, 6);
    }

    #[test]
    fn test_failed_review_resets() {
        let result = calculate_sm2(0, 5, 2.5, 30);
        assert_eq!(result.repetitions, 0);
        assert_eq!(result.interval_days, 1);
    }

    #[test]
    fn test_ease_factor_minimum() {
        // Multiple failures should not drop ease below 1.3
        let result = calculate_sm2(3, 0, 1.2, 0);
        assert!(result.ease_factor >= MIN_EASE_FACTOR);
    }
}
