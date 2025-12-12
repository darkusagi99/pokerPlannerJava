# Multi-stage Dockerfile for Poker Planner (Actix Web)

# -------- Builder stage --------
FROM rust:1-bookworm AS builder

WORKDIR /app

# Copy actual sources
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY resources ./resources

# Build release binary
RUN cargo build --release

# -------- Runtime stage --------
FROM debian:bookworm-slim AS runtime

WORKDIR /app

# Copy the compiled binary and resources
COPY --from=builder /app/target/release/pokerPlanner /app/pokerPlanner
COPY --from=builder /app/resources /app/resources


CMD ["/app/pokerPlanner"]

EXPOSE 8080

