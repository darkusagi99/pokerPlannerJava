# Multi-stage Dockerfile for Poker Planner (Actix Web)

# -------- Builder stage --------
FROM rust:1-bookworm AS builder

WORKDIR /app

# Cache dependencies
COPY Cargo.toml Cargo.lock ./
RUN mkdir -p src && echo "fn main(){}" > src/main.rs && \
    cargo build --release || true

# Copy actual sources
COPY src ./src
COPY resources ./resources

# Build release binary
RUN cargo build --release

# -------- Runtime stage --------
FROM debian:bookworm-slim AS runtime

RUN apt-get update && \
    apt-get install -y --no-install-recommends ca-certificates && \
    rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy the compiled binary and resources
COPY --from=builder /app/target/release/pokerPlanner /app/pokerPlanner
COPY --from=builder /app/resources /app/resources

# Non-root user
RUN useradd -m -u 10001 appuser && \
    chown -R appuser:appuser /app
USER appuser

EXPOSE 8080

CMD ["/app/pokerPlanner"]
