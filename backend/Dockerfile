# Backend Dockerfile - Rust Axum API
FROM rust:slim-bookworm AS builder

WORKDIR /app

# Install dependencies
RUN apt-get update && apt-get install -y pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*

# Copy entire workspace (needed for workspace resolution)
COPY Cargo.toml ./Cargo.toml
COPY backend ./backend
COPY frontend ./frontend

# Build backend and utility binaries
RUN cargo build --release -p tito-backend
RUN cargo build --release --bin create_user
RUN cargo build --release --bin import_cards

# Runtime stage
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y ca-certificates libssl3 && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/tito-backend /app/tito-backend
COPY --from=builder /app/target/release/create_user /app/create_user
COPY --from=builder /app/target/release/import_cards /app/import_cards

ENV DATABASE_URL=postgres://tito:tito_secret@postgres:5432/tito_db
ENV RUST_LOG=tito_backend=info,tower_http=info

EXPOSE 8080

CMD ["/app/tito-backend"]
