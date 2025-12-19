//! API client for communicating with the TITO backend

use gloo_net::http::Request;
use uuid::Uuid;
use web_sys::window;

use crate::models::*;

/// Base URL for the API
const API_BASE: &str = "/api";

/// Local storage key for JWT token
const TOKEN_KEY: &str = "tito_token";

/// API client error type
#[derive(Debug, Clone)]
pub struct ApiError {
    pub message: String,
    pub status: Option<u16>,
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl From<gloo_net::Error> for ApiError {
    fn from(err: gloo_net::Error) -> Self {
        ApiError {
            message: err.to_string(),
            status: None,
        }
    }
}

type Result<T> = std::result::Result<T, ApiError>;

// ============================================================================
// Token Management
// ============================================================================

/// Get the stored JWT token
pub fn get_token() -> Option<String> {
    window()
        .and_then(|w| w.local_storage().ok())
        .flatten()
        .and_then(|storage| storage.get_item(TOKEN_KEY).ok())
        .flatten()
}

/// Store the JWT token
pub fn set_token(token: &str) {
    if let Some(storage) = window()
        .and_then(|w| w.local_storage().ok())
        .flatten()
    {
        let _ = storage.set_item(TOKEN_KEY, token);
    }
}

/// Remove the stored JWT token
pub fn clear_token() {
    if let Some(storage) = window()
        .and_then(|w| w.local_storage().ok())
        .flatten()
    {
        let _ = storage.remove_item(TOKEN_KEY);
    }
}

/// Check if user is authenticated
pub fn is_authenticated() -> bool {
    get_token().is_some()
}

/// Helper to add auth header to request
fn add_auth_header(request: gloo_net::http::RequestBuilder) -> gloo_net::http::RequestBuilder {
    if let Some(token) = get_token() {
        request.header("Authorization", &format!("Bearer {}", token))
    } else {
        request
    }
}

// ============================================================================
// Auth API
// ============================================================================

/// Register a new user
pub async fn register(req: RegisterRequest) -> Result<AuthResponse> {
    let response = Request::post(&format!("{}/auth/register", API_BASE))
        .json(&req)?
        .send()
        .await?;
    
    if response.ok() {
        let auth_response: AuthResponse = response.json().await?;
        set_token(&auth_response.token);
        Ok(auth_response)
    } else {
        let status = response.status();
        let message = response.text().await.unwrap_or_else(|_| "Registration failed".to_string());
        Err(ApiError {
            message,
            status: Some(status),
        })
    }
}

/// Login an existing user
pub async fn login(req: LoginRequest) -> Result<AuthResponse> {
    let response = Request::post(&format!("{}/auth/login", API_BASE))
        .json(&req)?
        .send()
        .await?;
    
    if response.ok() {
        let auth_response: AuthResponse = response.json().await?;
        set_token(&auth_response.token);
        Ok(auth_response)
    } else {
        let status = response.status();
        let message = response.text().await.unwrap_or_else(|_| "Login failed".to_string());
        Err(ApiError {
            message,
            status: Some(status),
        })
    }
}

/// Get current user info
pub async fn get_me() -> Result<User> {
    let response = add_auth_header(Request::get(&format!("{}/auth/me", API_BASE)))
        .send()
        .await?;
    
    if response.ok() {
        response.json().await.map_err(Into::into)
    } else {
        let status = response.status();
        if status == 401 {
            clear_token();
        }
        Err(ApiError {
            message: format!("Failed to fetch user: {}", status),
            status: Some(status),
        })
    }
}

/// Logout user (client-side only)
pub fn logout() {
    clear_token();
}

// ============================================================================
// Deck API
// ============================================================================

/// Fetch all decks with statistics
pub async fn get_decks() -> Result<Vec<DeckWithStats>> {
    let response = add_auth_header(Request::get(&format!("{}/decks", API_BASE)))
        .send()
        .await?;
    
    if response.ok() {
        response.json().await.map_err(Into::into)
    } else {
        let status = response.status();
        if status == 401 {
            clear_token();
        }
        Err(ApiError {
            message: format!("Failed to fetch decks: {}", status),
            status: Some(status),
        })
    }
}

/// Get a single deck by ID
pub async fn get_deck(id: Uuid) -> Result<Deck> {
    let response = add_auth_header(Request::get(&format!("{}/decks/{}", API_BASE, id)))
        .send()
        .await?;
    
    if response.ok() {
        response.json().await.map_err(Into::into)
    } else {
        let status = response.status();
        if status == 401 {
            clear_token();
        }
        Err(ApiError {
            message: format!("Failed to fetch deck: {}", status),
            status: Some(status),
        })
    }
}

/// Create a new deck
pub async fn create_deck(req: CreateDeckRequest) -> Result<Deck> {
    let response = add_auth_header(Request::post(&format!("{}/decks", API_BASE)))
        .json(&req)?
        .send()
        .await?;
    
    if response.ok() {
        response.json().await.map_err(Into::into)
    } else {
        let status = response.status();
        if status == 401 {
            clear_token();
        }
        Err(ApiError {
            message: format!("Failed to create deck: {}", status),
            status: Some(status),
        })
    }
}

/// Update an existing deck
pub async fn update_deck(id: Uuid, req: UpdateDeckRequest) -> Result<Deck> {
    let response = add_auth_header(Request::put(&format!("{}/decks/{}", API_BASE, id)))
        .json(&req)?
        .send()
        .await?;
    
    if response.ok() {
        response.json().await.map_err(Into::into)
    } else {
        let status = response.status();
        if status == 401 {
            clear_token();
        }
        Err(ApiError {
            message: format!("Failed to update deck: {}", status),
            status: Some(status),
        })
    }
}

/// Delete a deck
pub async fn delete_deck(id: Uuid) -> Result<()> {
    let response = add_auth_header(Request::delete(&format!("{}/decks/{}", API_BASE, id)))
        .send()
        .await?;
    
    if response.ok() {
        Ok(())
    } else {
        let status = response.status();
        if status == 401 {
            clear_token();
        }
        Err(ApiError {
            message: format!("Failed to delete deck: {}", status),
            status: Some(status),
        })
    }
}

// ============================================================================
// Card API
// ============================================================================

/// Get all cards in a deck
pub async fn get_cards(deck_id: Uuid) -> Result<Vec<Card>> {
    let response = add_auth_header(Request::get(&format!("{}/decks/{}/cards", API_BASE, deck_id)))
        .send()
        .await?;
    
    if response.ok() {
        response.json().await.map_err(Into::into)
    } else {
        let status = response.status();
        if status == 401 {
            clear_token();
        }
        Err(ApiError {
            message: format!("Failed to fetch cards: {}", status),
            status: Some(status),
        })
    }
}

/// Get a single card
pub async fn get_card(id: Uuid) -> Result<Card> {
    let response = add_auth_header(Request::get(&format!("{}/cards/{}", API_BASE, id)))
        .send()
        .await?;
    
    if response.ok() {
        response.json().await.map_err(Into::into)
    } else {
        let status = response.status();
        if status == 401 {
            clear_token();
        }
        Err(ApiError {
            message: format!("Failed to fetch card: {}", status),
            status: Some(status),
        })
    }
}

/// Create a new card
pub async fn create_card(req: CreateCardRequest) -> Result<Card> {
    let response = add_auth_header(Request::post(&format!("{}/cards", API_BASE)))
        .json(&req)?
        .send()
        .await?;
    
    if response.ok() {
        response.json().await.map_err(Into::into)
    } else {
        let status = response.status();
        if status == 401 {
            clear_token();
        }
        Err(ApiError {
            message: format!("Failed to create card: {}", status),
            status: Some(status),
        })
    }
}

/// Update an existing card
pub async fn update_card(id: Uuid, req: UpdateCardRequest) -> Result<Card> {
    let response = add_auth_header(Request::put(&format!("{}/cards/{}", API_BASE, id)))
        .json(&req)?
        .send()
        .await?;
    
    if response.ok() {
        response.json().await.map_err(Into::into)
    } else {
        let status = response.status();
        if status == 401 {
            clear_token();
        }
        Err(ApiError {
            message: format!("Failed to update card: {}", status),
            status: Some(status),
        })
    }
}

/// Delete a card
pub async fn delete_card(id: Uuid) -> Result<()> {
    let response = add_auth_header(Request::delete(&format!("{}/cards/{}", API_BASE, id)))
        .send()
        .await?;
    
    if response.ok() {
        Ok(())
    } else {
        let status = response.status();
        if status == 401 {
            clear_token();
        }
        Err(ApiError {
            message: format!("Failed to delete card: {}", status),
            status: Some(status),
        })
    }
}

// ============================================================================
// Study API
// ============================================================================

/// Get cards for study session
pub async fn get_study_session(deck_id: Option<Uuid>, cram: bool) -> Result<StudySession> {
    let mut url = format!("{}/study", API_BASE);
    let mut params = Vec::new();
    
    if let Some(id) = deck_id {
        params.push(format!("deck_id={}", id));
    }
    if cram {
        params.push("cram=true".to_string());
    }
    
    if !params.is_empty() {
        url = format!("{}?{}", url, params.join("&"));
    }
    
    let response = add_auth_header(Request::get(&url)).send().await?;
    
    if response.ok() {
        response.json().await.map_err(Into::into)
    } else {
        let status = response.status();
        if status == 401 {
            clear_token();
        }
        Err(ApiError {
            message: format!("Failed to fetch study session: {}", status),
            status: Some(status),
        })
    }
}

/// Submit a card review
pub async fn submit_review(req: SubmitReviewRequest) -> Result<CardReview> {
    let response = add_auth_header(Request::post(&format!("{}/review", API_BASE)))
        .json(&req)?
        .send()
        .await?;
    
    if response.ok() {
        response.json().await.map_err(Into::into)
    } else {
        let status = response.status();
        if status == 401 {
            clear_token();
        }
        Err(ApiError {
            message: format!("Failed to submit review: {}", status),
            status: Some(status),
        })
    }
}

// ============================================================================
// Statistics API
// ============================================================================

/// Get overall statistics
pub async fn get_stats() -> Result<OverallStats> {
    let response = add_auth_header(Request::get(&format!("{}/stats", API_BASE)))
        .send()
        .await?;
    
    if response.ok() {
        response.json().await.map_err(Into::into)
    } else {
        let status = response.status();
        if status == 401 {
            clear_token();
        }
        Err(ApiError {
            message: format!("Failed to fetch stats: {}", status),
            status: Some(status),
        })
    }
}

// ============================================================================
// Settings API
// ============================================================================

/// Get user settings
pub async fn get_settings() -> Result<Settings> {
    let response = add_auth_header(Request::get(&format!("{}/settings", API_BASE)))
        .send()
        .await?;
    
    if response.ok() {
        response.json().await.map_err(Into::into)
    } else {
        let status = response.status();
        if status == 401 {
            clear_token();
        }
        Err(ApiError {
            message: format!("Failed to fetch settings: {}", status),
            status: Some(status),
        })
    }
}

/// Update user settings
pub async fn update_settings(req: UpdateSettingsRequest) -> Result<Settings> {
    let response = add_auth_header(Request::put(&format!("{}/settings", API_BASE)))
        .json(&req)?
        .send()
        .await?;
    
    if response.ok() {
        response.json().await.map_err(Into::into)
    } else {
        let status = response.status();
        if status == 401 {
            clear_token();
        }
        Err(ApiError {
            message: format!("Failed to update settings: {}", status),
            status: Some(status),
        })
    }
}
