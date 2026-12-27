FROM rust:1-bookworm AS build
WORKDIR /app
COPY Cargo.toml ./
COPY src ./src
RUN cargo build --release

FROM debian:bookworm-slim
COPY --from=build /app/target/release/cassandra-api /usr/local/bin/cassandra-api
EXPOSE 8081
CMD ["cassandra-api"]
