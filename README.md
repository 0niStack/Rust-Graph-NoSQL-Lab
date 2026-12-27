# rust-graph-nosql

Two small Rust (Axum) APIs, each backed by a different kind of database, so you can see
**why** each database exists and what it is good at.

| Folder | Database | Type | API port | DB ports |
|---|---|---|---|---|
| `01-neo4j` | Neo4j 5 | Graph database | 8080 | 7474 (browser), 7687 (bolt) |
| `02-cassandra` | Apache Cassandra 5 | Wide-column NoSQL | 8081 | 9042 (CQL) |

## Objective of each database

### Neo4j (graph database)
**Objective: store and query *relationships* between things.**
Data is nodes (people) and edges (friendships). Questions like "who are the friends of my
friends that I don't know yet?" are one short query, while in SQL they need several self-joins
that get slower with each hop. Typical uses: social networks, recommendations, fraud rings,
network/IT topology, knowledge graphs.
In this demo: `Person` nodes, `FRIENDS_WITH` relationships, friend recommendations.

### Cassandra (NoSQL, wide-column)
**Objective: absorb a huge volume of writes, spread across many nodes, with no single point of failure.**
Data is modelled around the query: a partition key decides which node stores the data, and a
clustering key sorts rows inside the partition. It scales horizontally and stays available when
nodes die, but it does not do joins or ad-hoc queries. Typical uses: event/audit logs,
IoT/time-series, messaging, activity feeds.
In this demo: an `events` table, partitioned by `user_id`, sorted newest first.

### Quick comparison
| | Neo4j | Cassandra |
|---|---|---|
| Strength | Multi-hop relationship queries | Massive write throughput, high availability |
| Data model | Nodes + relationships | Tables designed per query |
| Query language | Cypher | CQL |
| Weakness | Harder to scale writes horizontally | No joins, query must match the key design |

## Run

Requirements: Docker (or Podman with `podman-compose`) and `make`.

```bash
make neo4j-up        # start Neo4j + API on :8080
make neo4j-test      # run sample requests

make cassandra-up    # start Cassandra + API on :8081  (first start takes ~1-2 min)
make cassandra-test

make down            # stop everything
```
