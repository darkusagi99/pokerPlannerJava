# Multi-stage Dockerfile for Poker Planner (Actix Web)

# -------- Builder stage --------
# Use latest stable Rust for building and produce a MUSL-linked binary compatible with Alpine runtime
FROM rust:latest AS builder

WORKDIR /app

# Copy actual sources
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY resources ./resources

# Install MUSL toolchain and add MUSL target for static-ish linking
RUN apt-get update && apt-get install -y musl-tools && rustup target add x86_64-unknown-linux-musl

# Build release binary for MUSL target (compatible with Alpine)
RUN cargo build --release --target x86_64-unknown-linux-musl

# -------- Runtime stage --------
# Switch to Alpine for a smaller runtime image
FROM alpine:3.20 AS runtime

WORKDIR /app

# Copy the compiled binary and resources
COPY --from=builder /app/target/x86_64-unknown-linux-musl/release/pokerPlanner /app/pokerPlanner
COPY --from=builder /app/resources /app/resources


CMD ["/app/pokerPlanner"]

EXPOSE 8080

