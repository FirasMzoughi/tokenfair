# syntax=docker/dockerfile:1
# Build a small static binary with musl, then copy it into a tiny Alpine image.
FROM rust:1-alpine AS build
RUN apk add --no-cache musl-dev
WORKDIR /src
# Cache dependencies first.
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo 'fn main() {}' > src/main.rs && echo '' > src/lib.rs \
    && cargo build --release --locked || true
COPY src ./src
COPY static ./static
RUN touch src/main.rs src/lib.rs && cargo build --release --locked \
    && cp target/release/tokenfair /tokenfair

FROM alpine:3.21
RUN apk add --no-cache ca-certificates \
    && adduser -D -H -u 10001 tokenfair \
    && mkdir -p /data /etc/tokenfair && chown tokenfair /data
COPY --from=build /tokenfair /usr/local/bin/tokenfair
USER tokenfair
WORKDIR /data
ENV TOKENFAIR_CONFIG=/etc/tokenfair/tokenfair.toml
EXPOSE 8080
HEALTHCHECK --interval=30s --timeout=3s --retries=3 CMD wget -qO- http://127.0.0.1:8080/healthz || exit 1
ENTRYPOINT ["/usr/local/bin/tokenfair"]
