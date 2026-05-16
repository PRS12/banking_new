FROM rust:1.78-bookworm AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock* ./
COPY src ./src
RUN cargo build --release

FROM debian:bookworm-slim
RUN useradd --system --uid 10001 payment
COPY --from=builder /app/target/release/banking-payment-platform /usr/local/bin/banking-payment-platform
USER 10001
EXPOSE 8080
ENTRYPOINT ["/usr/local/bin/banking-payment-platform"]
