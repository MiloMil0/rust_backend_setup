FROM rust:1.93 AS builder

WORKDIR /app
COPY . .
RUN cargo build --release

FROM gcr.io/distroless/cc-debian12

WORKDIR /app
COPY --from=builder /app/target/release/backend .
COPY --from=builder /app/migrations ./migrations

CMD ["./backend"]
