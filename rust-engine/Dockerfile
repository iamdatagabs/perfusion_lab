FROM rust:1.85-alpine AS builder
WORKDIR /app
COPY Cargo.toml ./
COPY src ./src
RUN cargo build --release --bin perfusionlab-rust-api

FROM alpine:3.21
RUN addgroup -S app && adduser -S app -G app
COPY --from=builder /app/target/release/perfusionlab-rust-api /usr/local/bin/perfusionlab-rust-api
USER app
EXPOSE 8081
ENV PORT=8081
ENTRYPOINT ["/usr/local/bin/perfusionlab-rust-api"]
