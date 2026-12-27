# 02-cassandra: NoSQL (Cassandra) + Rust API

## Objective of Cassandra here
Store a high-volume stream of **user events** (activity log) with fast append-only writes.
The table is designed for one query: "latest events of a user".

- Partition key `user_id`: all events of a user live together and are spread across nodes.
- Clustering key `event_id` (timeuuid, DESC): rows are stored already sorted, newest first.

## Run
```bash
docker compose up -d --build     # or: podman-compose up -d --build
./test.sh                        # first start takes ~1-2 min, wait for the API to answer
```
Inspect with CQL: `docker exec -it cassandra cqlsh -e "SELECT * FROM demo.events LIMIT 10;"`

## Endpoints (port 8081)
| Method | Path | Purpose |
|---|---|---|
| GET | `/health` | liveness |
| POST | `/events` | `{"user_id":"alice","kind":"login","payload":"..."}` |
| GET | `/events/{user_id}?limit=20` | latest events of a user |

## Stop
```bash
docker compose down -v
```

## Note
Single node, replication factor 1, for learning only. Production uses 3+ nodes,
`NetworkTopologyStrategy` and RF=3.
