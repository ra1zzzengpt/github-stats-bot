FROM rust:latest AS builder

WORKDIR /bot

RUN apt-get update && apt-get install -y --no-install-recommends  \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY . .

RUN cargo build --release

FROM debian:trixie-slim AS runner

WORKDIR /bot

RUN apt-get update && apt-get install -y --no-install-recommends \
    libssl3t64 \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /bot/target/release/github-stats-bot github-stats-bot

CMD ["./github-stats-bot"]