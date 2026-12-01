//! Live Postgres pgvector: L2 / cosine / neg-IP distance `ORDER BY … LIMIT k`.
//!
//! Requires `TEST_DB_PORT=5434` and a pgvector-capable server
//! (`pgvector/pgvector:pg16`). Fails hard when the server or extension is absent.

#[path = "fixtures/pgvector_schema.rs"]
pub mod schema;

use toolu_orm_connection::{DbConnection, PgConfig, PgDatabase};
use toolu_orm_core::dialect::Dialect;
use toolu_orm_core::expr::OrderBy;
use toolu_orm_core::pgvector::PgVectorOps;
use toolu_orm_core::value::Value;
use toolu_orm_core::vector::{L2Hit, L2TopK};
use toolu_orm_macros::FromRow;
use toolu_orm_query::select::SelectBuilder;

use schema::{EMBEDDING, ID, SEED};

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[derive(FromRow, Debug, Clone, PartialEq)]
struct Hit {
  id: String,
}

#[derive(FromRow, Debug, Clone, PartialEq)]
struct ScoredHit {
  id: String,
  distance: f64,
}

async fn seeded_client(
  schema_name: &str,
) -> Result<tokio_postgres::Client, Box<dyn std::error::Error>> {
  let conn_str = format!(
    "host={} port={} user={} password={} dbname={}",
    std::env::var("TEST_DB_HOST").unwrap_or_else(|_| "localhost".to_owned()),
    std::env::var("TEST_DB_PORT").unwrap_or_else(|_| "5434".to_owned()),
    std::env::var("TEST_DB_USER").unwrap_or_else(|_| "toolu".to_owned()),
    std::env::var("TEST_DB_PASSWORD").unwrap_or_else(|_| "toolu".to_owned()),
    std::env::var("TEST_DB_NAME").unwrap_or_else(|_| "toolu".to_owned()),
  );
  let (client, connection) = tokio_postgres::connect(&conn_str, tokio_postgres::NoTls).await?;
  tokio::spawn(async move {
    if let Err(e) = connection.await {
      eprintln!("postgres connection task ended with error: {e}");
    }
  });

  // The extension is database-wide, so parallel test processes share this lock.
  client
    .batch_execute(
      "SELECT pg_advisory_xact_lock(hashtext('toolu-orm:install-vector')); \
       CREATE EXTENSION IF NOT EXISTS vector",
    )
    .await
    .map_err(|e| {
      format!("pgvector extension unavailable (need image pgvector/pgvector:pg16): {e}")
    })?;

  client
    .batch_execute(&format!(
      "DROP SCHEMA IF EXISTS {schema_name} CASCADE; CREATE SCHEMA {schema_name}; \
       SET search_path TO {schema_name}, public; {}",
      schema::DDL
    ))
    .await?;

  for (id, embedding) in SEED {
    let embedding = *embedding;
    client
      .execute(
        "INSERT INTO items (id, embedding) VALUES ($1, CAST($2 AS text)::vector)",
        &[&id, &embedding],
      )
      .await?;
  }
  Ok(client)
}

#[tokio::test]
async fn l2_top_k_returns_nearest_neighbour_first() -> TestResult {
  let client = seeded_client("q_pgvec_l2").await?;
  let dist = EMBEDDING.l2_distance_for(Dialect::Postgres, &[1.0, 0.0, 0.0])?;

  let hits: Vec<ScoredHit> = SelectBuilder::new("items")
    .columns_raw(&["id"])
    .column_expr(&format!("({})::float8", dist.sql()), "distance")
    .order_by(OrderBy::alias_asc("distance"))
    .limit(2)
    .fetch_all(&client)
    .await?;

  assert_eq!(
    hits.iter().map(|h| h.id.as_str()).collect::<Vec<_>>(),
    vec!["near", "origin"]
  );
  let first = hits.first().ok_or("expected a hit")?;
  let second = hits.get(1).ok_or("expected a second hit")?;
  assert!(first.distance < second.distance);
  Ok(())
}

#[tokio::test]
async fn order_by_distance_without_projection_still_ranks() -> TestResult {
  let client = seeded_client("q_pgvec_order").await?;
  let dist = EMBEDDING.l2_distance_for(Dialect::Postgres, &[1.0, 0.0, 0.0])?;

  let hits: Vec<Hit> = SelectBuilder::new("items")
    .columns_raw(&["id"])
    .order_by(dist)
    .limit(1)
    .fetch_all(&client)
    .await?;

  assert_eq!(hits, vec![Hit { id: "near".into() }]);
  Ok(())
}

#[tokio::test]
async fn cosine_and_neg_inner_product_run_on_live_server() -> TestResult {
  let client = seeded_client("q_pgvec_ops").await?;

  let cosine = EMBEDDING.cosine_distance_for(Dialect::Postgres, &[1.0, 0.0, 0.0])?;
  let hits: Vec<Hit> = SelectBuilder::new("items")
    .columns_raw(&["id"])
    .order_by(cosine.asc())
    .limit(1)
    .fetch_all(&client)
    .await?;
  let nearest = hits.first().ok_or("expected a cosine hit")?;
  assert_eq!(nearest.id, "near");

  let nip = EMBEDDING.neg_inner_product_for(Dialect::Postgres, &[1.0, 0.0, 0.0])?;
  let hits: Vec<Hit> = SelectBuilder::new("items")
    .columns_raw(&["id"])
    .order_by(nip.asc())
    .limit(1)
    .fetch_all(&client)
    .await?;
  // Highest inner product with [1,0,0] among seeds is `far` ([10,0,0]);
  // `<#>` is negative IP so ASC picks the largest IP first.
  let nearest = hits.first().ok_or("expected a neg-IP hit")?;
  assert_eq!(nearest.id, "far");
  Ok(())
}

#[tokio::test]
async fn portable_l2_top_k_reads_unindexed_nearest_hits_through_shared_connection() -> TestResult {
  let db = PgDatabase::init(&PgConfig::for_test("toolu")).await?;
  let conn = db.connect().await?;
  conn
    .execute_batch(
      "BEGIN; SELECT pg_advisory_xact_lock(hashtext('toolu-orm:install-vector')); \
       CREATE EXTENSION IF NOT EXISTS vector; COMMIT; \
       DROP SCHEMA IF EXISTS q_pgvec_portable CASCADE; CREATE SCHEMA q_pgvec_portable; \
       SET search_path TO q_pgvec_portable, public; \
       CREATE TABLE items (id TEXT PRIMARY KEY, embedding vector(3) NOT NULL)",
    )
    .await?;
  for (id, embedding) in SEED {
    conn
      .execute_sql(
        "INSERT INTO items (id, embedding) VALUES ($1, CAST($2 AS text)::vector)",
        vec![
          Value::Text((*id).to_owned()),
          Value::Text((*embedding).to_owned()),
        ],
      )
      .await?;
  }

  let request = L2TopK::<3>::new(EMBEDDING, &[0.0, 0.0, 0.0], 2, &[&ID])?;
  let rows: Vec<ScoredHit> = SelectBuilder::from_l2_top_k(&request, conn.dialect())?
    .fetch_all_on(&conn)
    .await?;
  let hits = rows
    .into_iter()
    .map(|row| L2Hit::new(Hit { id: row.id }, row.distance))
    .collect::<Result<Vec<_>, _>>()?;
  assert_eq!(hits.len(), 2);
  assert_eq!(
    hits.first().ok_or("missing nearest hit")?.row().id,
    "origin"
  );
  assert_eq!(hits.first().ok_or("missing nearest hit")?.distance(), 0.0);
  assert_eq!(hits.get(1).ok_or("missing second hit")?.row().id, "near");
  assert_eq!(hits.get(1).ok_or("missing second hit")?.distance(), 1.0);
  Ok(())
}
