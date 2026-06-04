# Builder stage
FROM rust:1.81 AS builder
WORKDIR /usr/src/sygkomidh-rust

# Cache dependencies
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY migrations ./migrations
COPY src/templates ./src/templates
COPY static ./static

RUN cargo build --release

# Runtime stage
FROM debian:bookworm-slim
WORKDIR /app

# Install ca-certificates for TLS and networking
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*

COPY --from=builder /usr/src/sygkomidh-rust/target/release/sygkomidh-rust ./sygkomidh-rust
COPY --from=builder /usr/src/sygkomidh-rust/migrations ./migrations
COPY --from=builder /usr/src/sygkomidh-rust/static ./static
COPY --from=builder /usr/src/sygkomidh-rust/src/templates ./src/templates

RUN mkdir -p ./uploads

ENV HOST=0.0.0.0
ENV PORT=3000
ENV RUST_LOG=info
ENV UPLOAD_DIR=./uploads

EXPOSE 3000

CMD ["./sygkomidh-rust"]
