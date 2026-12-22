# syntax=docker/dockerfile:1

# ---- Frontend assets -> public/build ----
FROM node:24-slim AS assets
WORKDIR /app

COPY package.json package-lock.json ./
RUN npm ci

COPY vite.config.ts tsconfig.json ./
COPY public ./public
COPY resources ./resources
RUN npm run build

# ---- Release binary, migrations compiled in ----
FROM rust:1-slim-trixie AS binary
WORKDIR /app

RUN apt-get update \
    && apt-get install -y --no-install-recommends cmake g++ make \
    && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock build.rs ./
COPY build ./build
COPY packages ./packages
COPY database ./database
COPY resources/views ./resources/views
# build.rs reads these two to find missing translations.
COPY resources/lang ./resources/lang
COPY resources/js ./resources/js
COPY src ./src

RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release --locked --bin laravel-rust-playground \
    && cp target/release/laravel-rust-playground /usr/local/bin/app

# ---- Runtime: the binary plus the folders it reads ----
FROM debian:trixie-slim
WORKDIR /app

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --home-dir /app app

COPY --from=binary /usr/local/bin/app /usr/local/bin/app
COPY --from=assets /app/public ./public
COPY resources/views ./resources/views
COPY resources/lang ./resources/lang
RUN mkdir -p storage/app/public storage/app/private storage/logs && chown -R app:app storage

USER app

ENV APP_ENV=production \
    APP_DEBUG=false \
    APP_BASE_PATH=/app \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000 \
    LOG_CHANNEL=stderr

EXPOSE 8000

# The web service migrates before it serves, since Easypanel has no pre-deploy hook.
# Worker services override the command: `app queue:work` and `app schedule:work`.
CMD ["sh", "-c", "app migrate --force && exec app"]
