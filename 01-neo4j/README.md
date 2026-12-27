# 01-neo4j: Graph database + Rust API

## Objective of Neo4j here
Model people and friendships as a **graph** and answer relationship questions
(friends, friends-of-friends, recommendations) with a single Cypher query.

## Run
```bash
docker compose up -d --build     # or: podman-compose up -d --build
./test.sh
```
Neo4j Browser: http://localhost:7474 (user `neo4j`, password `password123`).
Try in the browser: `MATCH (n)-[r]->(m) RETURN n,r,m`

## Endpoints (port 8080)
| Method | Path | Purpose |
|---|---|---|
| GET | `/health` | liveness |
| POST | `/seed` | load sample graph |
| POST | `/people` | `{"name":"Frank","city":"Kampot"}` |
| POST | `/friendships` | `{"from":"Frank","to":"Eve"}` |
| GET | `/people/{name}/friends` | direct friends |
| GET | `/people/{name}/recommendations` | friends-of-friends, ranked by mutual friends |

## Stop
```bash
docker compose down -v
```
