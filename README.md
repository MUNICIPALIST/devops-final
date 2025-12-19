# 🧠 TITO - Spaced Repetition Flashcard App

A modern flashcard application built entirely in Rust, featuring:
- **Frontend**: Leptos + WebAssembly (WASM)
- **Backend**: Axum REST API
- **Database**: PostgreSQL with Docker

## Features

### ✅ Implemented
- 📚 **Deck Management** - Create, edit, delete decks
- 📝 **Flashcard CRUD** - Full card management with front/back
- 🔄 **Spaced Repetition** - SM-2 algorithm for optimal learning
- 📊 **Statistics** - Track progress, streak, retention rate
- ⚙️ **Settings** - Customize new cards/day, reviews/day, theme
- 🎨 **Modern UI** - Cyberpunk/neon-inspired dark theme
- 📱 **Responsive** - Works on desktop and mobile

### 🚧 Future Enhancements
- Keyboard shortcuts for study sessions
- Card search and filtering
- Import/Export functionality (CSV, Anki format)
- Rich text / Markdown support in cards
- Multiple card types (cloze deletion, etc.)
- Study reminders and notifications
- Light theme option

## Prerequisites

- **Rust** (latest stable) - [Install Rust](https://rustup.rs/)
- **Docker & Docker Compose** - [Install Docker](https://docs.docker.com/get-docker/)
- **Trunk** (for building WASM frontend) - `cargo install trunk`
- **wasm32 target** - `rustup target add wasm32-unknown-unknown`

## Quick Start

### Option 1: Docker (Recommended - One Command!)

```bash
cd TITO-app
docker-compose up --build
```

**Access the app at: http://localhost:3000**

This starts everything:
- PostgreSQL database
- Rust backend API
- Frontend with Nginx

### Option 2: Development Mode (Manual)

**1. Start the Database:**
```bash
docker-compose up postgres -d
```

**2. Start the Backend:**
```bash
cd backend
cargo run
```
API runs at `http://localhost:8080`

**3. Start the Frontend:**
```bash
cd frontend
trunk serve --open
```
App opens at `http://localhost:8081`

## Project Structure

```
TITO-app/
├── Cargo.toml              # Workspace configuration
├── docker-compose.yml      # PostgreSQL setup
├── init.sql                # Database schema
├── README.md
│
├── backend/
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs         # Server entry point
│       ├── db.rs           # Database operations
│       ├── handlers.rs     # API endpoints
│       ├── models.rs       # Data structures
│       └── spaced_repetition.rs  # SM-2 algorithm
│
└── frontend/
    ├── Cargo.toml
    ├── index.html          # HTML template
    ├── styles.css          # Styling
    └── src/
        ├── main.rs         # WASM entry point
        ├── lib.rs          # App root component
        ├── models.rs       # Shared types
        ├── api/            # HTTP client
        ├── components/     # Reusable UI components
        └── pages/          # Page components
```

## API Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/health` | Health check |
| GET | `/api/decks` | List all decks with stats |
| POST | `/api/decks` | Create a deck |
| GET | `/api/decks/:id` | Get deck by ID |
| PUT | `/api/decks/:id` | Update deck |
| DELETE | `/api/decks/:id` | Delete deck |
| GET | `/api/decks/:id/cards` | List cards in deck |
| POST | `/api/cards` | Create a card |
| GET | `/api/cards/:id` | Get card by ID |
| PUT | `/api/cards/:id` | Update card |
| DELETE | `/api/cards/:id` | Delete card |
| GET | `/api/study` | Get study session |
| POST | `/api/review` | Submit card review |
| GET | `/api/stats` | Get statistics |
| GET | `/api/settings` | Get settings |
| PUT | `/api/settings` | Update settings |

## SM-2 Algorithm

The spaced repetition system uses the SM-2 algorithm:

1. **Rating Options**:
   - Again (0): Complete blackout - reset to 1 day
   - Hard (2): Correct with difficulty
   - Good (3): Correct with some hesitation
   - Easy (5): Perfect recall

2. **Interval Calculation**:
   - First review: 1 day
   - Second review: 6 days
   - Subsequent: `interval × ease_factor`

3. **Ease Factor**: Adjusts based on performance (min 1.3)

## Development

### Backend Development

```bash
cd backend
cargo watch -x run  # Auto-reload on changes
```

### Frontend Development

```bash
cd frontend
trunk serve  # Hot-reload development server
```

### Database Reset

```bash
docker-compose down -v  # Remove volume
docker-compose up -d    # Recreate fresh
```

## Configuration

### Environment Variables (Backend)

| Variable | Default | Description |
|----------|---------|-------------|
| DATABASE_URL | postgres://tito:tito_secret@localhost:5432/tito_db | PostgreSQL connection |
| RUST_LOG | tito_backend=debug | Log level |

### Docker PostgreSQL

- User: `tito`
- Password: `tito_secret`
- Database: `tito_db`
- Port: `5432`

## Tech Stack

- **Frontend Framework**: [Leptos](https://leptos.dev/) - Rust reactive web framework
- **Backend Framework**: [Axum](https://github.com/tokio-rs/axum) - Ergonomic Rust web framework
- **Database**: PostgreSQL 16
- **ORM**: SQLx (compile-time checked queries)
- **WASM Bundler**: Trunk
- **Fonts**: Outfit, JetBrains Mono

## License

MIT License - Feel free to use and modify!

---

Built with 🦀 Rust + 🧠 Love for Learning
