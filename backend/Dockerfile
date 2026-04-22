FROM rust:1.80-alpine AS builder

WORKDIR /app

COPY Cargo.toml Cargo.lock ./
RUN cargo build --release

# Runtime stage
FROM alpine:latest

RUN apk add --no-cache postgresql-client

COPY --from=builder /app/target/release/hotspot-detector /app/

WORKDIR /app

EXPOSE 8888

CMD ["./hotspot-detector", "--config", "/app/config.yaml"]
