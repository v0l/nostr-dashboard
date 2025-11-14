FROM rust:trixie AS builder
WORKDIR /src
COPY . .
RUN cargo install --path api --root /app/build
RUN cargo install --path precompute --root /app/build
RUN cargo install --path sync --root /app/build

FROM rust:trixie
WORKDIR /app
LABEL org.opencontainers.image.source="https://github.com/v0l/nostr-dashboard"
LABEL org.opencontainers.image.licenses="MIT"
LABEL org.opencontainers.image.authors="Kieran"
COPY --from=builder /app/build .
ENTRYPOINT ["./bin/api"]