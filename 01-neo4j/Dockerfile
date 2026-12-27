FROM rust:1-bookworm AS build
WORKDIR /app
COPY Cargo.toml ./
COPY src ./src
RUN cargo build --release

FROM debian:bookworm-slim
COPY --from=build /app/target/release/neo4j-api /usr/local/bin/neo4j-api
EXPOSE 8080
CMD ["neo4j-api"]
