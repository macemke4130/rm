# Heroku builds this on every `git push heroku master`. Three stages:
# 1. build the Astro site, 2. compile the Rust server, 3. copy just the results into a small image.

FROM node:24-slim AS web
WORKDIR /app/web
COPY web/package.json web/package-lock.json ./
RUN npm ci
COPY web/ ./
RUN npm run build

FROM rust:1-slim-trixie AS server
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY server ./server
RUN cargo build --release -p server

FROM debian:trixie-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=server /app/target/release/server ./server
COPY --from=web /app/web/dist ./web/dist
# Heroku sets PORT, JAWSDB_URL (from the attached add-on) and JWT_SECRET.
CMD ["./server"]
