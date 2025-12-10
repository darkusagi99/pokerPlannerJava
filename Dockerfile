# Multi-stage Dockerfile for Poker Planner (Actix Web)

# -------- Builder stage --------
FROM rust:1-bookworm AS builder

WORKDIR /app

# Copy actual sources
COPY src ./src
COPY resources ./resources


EXPOSE 8080

