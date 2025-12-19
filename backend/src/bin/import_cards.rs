use std::fs;
use std::env;
use std::collections::HashMap;
use uuid::Uuid;
use chrono::Utc;
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;

#[derive(Debug)]
struct QuestionAnswer {
    question: String,
    answer: String,
}

async fn create_deck(pool: &PgPool, user_id: &str, deck_name: &str, description: &str) -> Result<Uuid, Box<dyn std::error::Error>> {
    let deck_id = Uuid::new_v4();
    let now = Utc::now();

    sqlx::query!(
        "INSERT INTO decks (id, user_id, name, description, created_at, updated_at) VALUES ($1, $2, $3, $4, $5, $6)",
        deck_id,
        Uuid::parse_str(user_id)?,
        deck_name,
        description,
        now,
        now
    )
    .execute(pool)
    .await?;

    Ok(deck_id)
}

async fn create_card(pool: &PgPool, deck_id: Uuid, front: &str, back: &str) -> Result<Uuid, Box<dyn std::error::Error>> {
    let card_id = Uuid::new_v4();
    let now = Utc::now();

    sqlx::query!(
        "INSERT INTO cards (id, deck_id, front, back, created_at, updated_at) VALUES ($1, $2, $3, $4, $5, $6)",
        card_id,
        deck_id,
        front,
        back,
        now,
        now
    )
    .execute(pool)
    .await?;

    // Create initial card review record
    sqlx::query!(
        "INSERT INTO card_reviews (card_id, ease_factor, interval_days, repetitions, next_review_at, created_at, updated_at) VALUES ($1, 2.5, 0, 0, $2, $2, $2)",
        card_id,
        now
    )
    .execute(pool)
    .await?;

    Ok(card_id)
}

fn parse_qa_pairs(content: &str) -> Vec<QuestionAnswer> {
    let mut pairs = Vec::new();
    let sections: Vec<&str> = content.split("--------------------------------------------------------------------------------").collect();

    for section in sections {
        let section = section.trim();
        if section.is_empty() {
            continue;
        }

        let lines: Vec<&str> = section.lines().map(|l| l.trim()).filter(|l| !l.is_empty()).collect();
        let mut question = String::new();
        let mut answer = String::new();
        let mut in_question = false;
        let mut in_answer = false;

        for line in lines {
            if line.starts_with("Вопрос ") {
                in_question = true;
                in_answer = false;
                // Skip the "Вопрос N:" line itself
                continue;
            } else if line == "Ответ:" {
                in_question = false;
                in_answer = true;
                continue;
            } else if in_question {
                if !question.is_empty() {
                    question.push('\n');
                }
                question.push_str(line);
            } else if in_answer {
                if !answer.is_empty() {
                    answer.push('\n');
                }
                answer.push_str(line);
            }
        }

        if !question.is_empty() && !answer.is_empty() {
            pairs.push(QuestionAnswer { question, answer });
        }
    }

    pairs
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        eprintln!("Usage: {} <user_id> <txt_file_path>", args[0]);
        std::process::exit(1);
    }

    let user_id = &args[1];
    let txt_file_path = &args[2];

    // Validate UUID format
    Uuid::parse_str(user_id)?;

    // Load environment variables
    dotenvy::dotenv().ok();

    // Database connection
    let database_url = env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://tito:tito_secret@localhost:5433/tito_db".to_string());

    println!("Connecting to database...");
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;
    println!("Database connected successfully");

    // Read the txt file
    println!("Reading file: {}", txt_file_path);
    let content = fs::read_to_string(txt_file_path)?;
    println!("File content length: {} characters", content.len());

    // Parse Q&A pairs
    let qa_pairs = parse_qa_pairs(&content);
    println!("Found {} Q&A pairs", qa_pairs.len());

    if qa_pairs.is_empty() {
        println!("No Q&A pairs found. Exiting.");
        return Ok(());
    }

    // Create deck
    let deck_name = "DevOps & Software Engineering Questions";
    let deck_description = "Comprehensive collection of questions about DevOps, software engineering, and development practices";
    println!("Creating deck: {}", deck_name);
    let deck_id = create_deck(&pool, user_id, deck_name, deck_description).await?;
    println!("Created deck with ID: {}", deck_id);

    // Create cards
    println!("Creating cards...");
    for (i, qa) in qa_pairs.iter().enumerate() {
        let card_id = create_card(&pool, deck_id, &qa.question, &qa.answer).await?;
        println!("Created card {}/{}: {}", i + 1, qa_pairs.len(), card_id);
    }

    println!("Import completed successfully!");
    println!("Created {} cards in deck '{}'", qa_pairs.len(), deck_name);

    Ok(())
}
