# Multi-service Dockerfile for TITO App
FROM rust:slim-bookworm AS builder

WORKDIR /app

# Install dependencies
RUN apt-get update && apt-get install -y pkg-config libssl-dev curl && rm -rf /var/lib/apt/lists/*

# Install wasm target and trunk for frontend
RUN rustup target add wasm32-unknown-unknown
RUN cargo install trunk

# Copy workspace
COPY Cargo.toml ./
COPY backend ./backend
COPY frontend ./frontend

# Build backend
RUN cargo build --release -p tito-backend

# Build frontend
WORKDIR /app/frontend
RUN trunk build --release

# Final image with all services
FROM debian:bookworm-slim

# Install runtime dependencies
RUN apt-get update && apt-get install -y ca-certificates libssl3 nginx postgresql postgresql-contrib && rm -rf /var/lib/apt/lists/*

# Create directories
RUN mkdir -p /app /var/lib/postgresql/data /var/run/postgresql /etc/postgres

# Copy backend binary
COPY --from=builder /app/target/release/tito-backend /app/tito-backend

# Copy frontend files
COPY --from=builder /app/frontend/dist /usr/share/nginx/html

# Copy nginx config
COPY frontend/nginx.conf /etc/nginx/conf.d/default.conf
RUN rm /etc/nginx/conf.d/default.conf.bak 2>/dev/null || true

# Copy database init script
COPY init.sql /docker-entrypoint-initdb.d/

# Setup PostgreSQL
USER postgres
RUN /usr/lib/postgresql/16/bin/initdb -D /var/lib/postgresql/data
USER root

# Create startup script
RUN echo '#!/bin/bash\n\
echo "Starting PostgreSQL..."\n\
su - postgres -c "/usr/lib/postgresql/16/bin/pg_ctl -D /var/lib/postgresql/data -l /var/lib/postgresql/logfile start"\n\
sleep 5\n\
echo "Starting TITO Backend..."\n\
DATABASE_URL="postgres://tito:tito_secret@localhost:5432/tito_db" /app/tito-backend &\n\
echo "Starting Nginx..."\n\
nginx -g "daemon off;"' > /start.sh && chmod +x /start.sh

EXPOSE 80 8080 5432

CMD ["/start.sh"]
