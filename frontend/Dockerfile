# Frontend Dockerfile - Rust Leptos WASM with Nginx
FROM rust:slim-bookworm AS builder

WORKDIR /app

# Install dependencies for WASM build
RUN apt-get update && apt-get install -y pkg-config libssl-dev curl && rm -rf /var/lib/apt/lists/*

# Install wasm target and trunk
RUN rustup target add wasm32-unknown-unknown
RUN cargo install trunk

# Copy entire workspace (needed for workspace resolution)
COPY Cargo.toml ./Cargo.toml
COPY backend ./backend
COPY frontend ./frontend

# Build the frontend
WORKDIR /app/frontend
RUN trunk build --release

# Serve with Nginx
FROM nginx:alpine

# Copy built files
COPY --from=builder /app/frontend/dist /usr/share/nginx/html

# Nginx config for SPA routing and API proxy
RUN rm /etc/nginx/conf.d/default.conf
COPY frontend/nginx.conf /etc/nginx/conf.d/default.conf

EXPOSE 80

CMD ["nginx", "-g", "daemon off;"]
