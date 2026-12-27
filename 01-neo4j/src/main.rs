use std::{env, fmt::Display, time::Duration};

use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use neo4rs::{query, Graph};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Clone)]
struct AppState {
    graph: Graph,
}

type ApiResult<T> = Result<Json<T>, (StatusCode, String)>;

fn err<E: Display>(e: E) -> (StatusCode, String) {
    (StatusCode::INTERNAL_SERVER_ERROR, e.to_string())
}

#[derive(Deserialize)]
struct NewPerson {
    name: String,
    #[serde(default)]
    city: String,
}

#[derive(Deserialize)]
struct NewFriendship {
    from: String,
    to: String,
}

#[derive(Serialize)]
struct Recommendation {
    name: String,
    mutual_friends: i64,
}

async fn health() -> Json<Value> {
    Json(json!({ "status": "ok", "database": "neo4j" }))
}

// Create (or update) a Person node.
async fn add_person(State(s): State<AppState>, Json(p): Json<NewPerson>) -> ApiResult<Value> {
    s.graph
        .run(
            query("MERGE (p:Person {name: $name}) SET p.city = $city")
                .param("name", p.name.clone())
                .param("city", p.city),
        )
        .await
        .map_err(err)?;
    Ok(Json(json!({ "created": p.name })))
}

// Create a FRIENDS_WITH relationship between two existing people.
async fn add_friendship(
    State(s): State<AppState>,
    Json(f): Json<NewFriendship>,
) -> ApiResult<Value> {
    s.graph
        .run(
            query(
                "MATCH (a:Person {name: $from}), (b:Person {name: $to})
                 MERGE (a)-[:FRIENDS_WITH]->(b)",
            )
            .param("from", f.from.clone())
            .param("to", f.to.clone()),
        )
        .await
        .map_err(err)?;
    Ok(Json(json!({ "friends": [f.from, f.to] })))
}

// Direct friends (relationship direction is ignored).
async fn friends(State(s): State<AppState>, Path(name): Path<String>) -> ApiResult<Vec<String>> {
    let mut rows = s
        .graph
        .execute(
            query(
                "MATCH (:Person {name: $name})-[:FRIENDS_WITH]-(f:Person)
                 RETURN DISTINCT f.name AS name ORDER BY name",
            )
            .param("name", name),
        )
        .await
        .map_err(err)?;
    let mut out = vec![];
    while let Some(row) = rows.next().await.map_err(err)? {
        let n: String = row.get("name").unwrap_or_default();
        out.push(n);
    }
    Ok(Json(out))
}

// Friends-of-friends that I'm not yet friends with, ranked by mutual friends.
// This multi-hop traversal is exactly what a graph database is built for.
async fn recommendations(
    State(s): State<AppState>,
    Path(name): Path<String>,
) -> ApiResult<Vec<Recommendation>> {
    let mut rows = s
        .graph
        .execute(
            query(
                "MATCH (me:Person {name: $name})-[:FRIENDS_WITH]-(f:Person)-[:FRIENDS_WITH]-(rec:Person)
                 WHERE rec <> me AND NOT (me)-[:FRIENDS_WITH]-(rec)
                 RETURN rec.name AS name, count(DISTINCT f) AS mutual
                 ORDER BY mutual DESC, name",
            )
            .param("name", name),
        )
        .await
        .map_err(err)?;
    let mut out = vec![];
    while let Some(row) = rows.next().await.map_err(err)? {
        let n: String = row.get("name").unwrap_or_default();
        let m: i64 = row.get("mutual").unwrap_or_default();
        out.push(Recommendation { name: n, mutual_friends: m });
    }
    Ok(Json(out))
}

// Load a small sample graph.
async fn seed(State(s): State<AppState>) -> ApiResult<Value> {
    s.graph
        .run(query(
            "MERGE (a:Person {name:'Alice', city:'Phnom Penh'})
             MERGE (b:Person {name:'Bob',   city:'Phnom Penh'})
             MERGE (c:Person {name:'Carol', city:'Siem Reap'})
             MERGE (d:Person {name:'Dara',  city:'Siem Reap'})
             MERGE (e:Person {name:'Eve',   city:'Battambang'})
             MERGE (a)-[:FRIENDS_WITH]->(b)
             MERGE (b)-[:FRIENDS_WITH]->(c)
             MERGE (b)-[:FRIENDS_WITH]->(d)
             MERGE (a)-[:FRIENDS_WITH]->(d)
             MERGE (c)-[:FRIENDS_WITH]->(e)",
        ))
        .await
        .map_err(err)?;
    Ok(Json(json!({ "seeded": 5 })))
}

async fn connect() -> Graph {
    let uri = env::var("NEO4J_URI").unwrap_or_else(|_| "127.0.0.1:7687".into());
    let user = env::var("NEO4J_USER").unwrap_or_else(|_| "neo4j".into());
    let pass = env::var("NEO4J_PASSWORD").unwrap_or_else(|_| "password123".into());
    loop {
        match Graph::new(uri.clone(), user.clone(), pass.clone()).await {
            Ok(g) => return g,
            Err(e) => {
                eprintln!("waiting for neo4j: {e}");
                tokio::time::sleep(Duration::from_secs(3)).await;
            }
        }
    }
}

#[tokio::main]
async fn main() {
    let graph = connect().await;
    graph
        .run(query(
            "CREATE CONSTRAINT person_name IF NOT EXISTS FOR (p:Person) REQUIRE p.name IS UNIQUE",
        ))
        .await
        .expect("create constraint");

    let app = Router::new()
        .route("/health", get(health))
        .route("/seed", post(seed))
        .route("/people", post(add_person))
        .route("/friendships", post(add_friendship))
        .route("/people/:name/friends", get(friends))
        .route("/people/:name/recommendations", get(recommendations))
        .with_state(AppState { graph });

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();
    println!("neo4j api listening on :8080");
    axum::serve(listener, app).await.unwrap();
}
