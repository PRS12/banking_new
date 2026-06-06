FROM rust:1.78-bookworm AS builder
WORKDIR /app
COPY Cargo.toml ./
COPY src ./src
RUN cargo build --release

FROM debian:bookworm-slim
RUN useradd --system --uid 10001 escrow
COPY --from=builder /app/target/release/escrow-backend /usr/local/bin/escrow-backend
USER 10001
EXPOSE 8081
ENTRYPOINT ["/usr/local/bin/escrow-backend"]
