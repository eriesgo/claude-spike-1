# Build stage
FROM rust:1.85-slim AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock* ./
COPY src ./src
RUN cargo build --release

# Runtime stage
FROM debian:bookworm-slim
COPY --from=builder /app/target/release/cli-hello /usr/local/bin/cli-hello
ENTRYPOINT ["cli-hello"]
