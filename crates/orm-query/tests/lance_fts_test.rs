//! Real Lance keyword search: ordered hits, bound quoted text, column errors.
#![cfg(feature = "lancedb")]

#[path = "fixtures/lance_update.rs"]
pub mod fixture;

use fixture::{open, TestResult};
use toolu_orm_connection::{DbConnection, DbError, LanceDbConnection};
use toolu_orm_core::{
  column::{Integer, Text},
  query_column::Column,
};
use toolu_orm_macros::FromRow;
use toolu_orm_query::{insert::InsertBuilder, lance_fts::LanceFts, select::SelectBuilder};

const ID: Column<Integer> = Column::new("docs", "id");
const BODY: Column<Text> = Column::new("docs", "body");
const VIEWS: Column<Integer> = Column::new("docs", "views");
// Deliberately mistyped handle: the database column is BIGINT.
const VIEWS_AS_TEXT: Column<Text> = Column::new("docs", "views");

#[derive(Debug, FromRow)]
struct Hit {
  id: i64,
  _score: f64,
}

#[derive(Debug, PartialEq, FromRow)]
struct Id {
  id: i64,
}

async fn seed(conn: &LanceDbConnection) -> TestResult {
  conn
    .execute_batch("CREATE TABLE docs (id BIGINT, body VARCHAR, views BIGINT)")
    .await?;
  for (id, body) in [
    (1_i64, "quick brown fox jumps over the fox"),
    (2, "lazy fox sleeps"),
    (3, "O'Brien walks the dog"),
    (4, "nothing to see"),
  ] {
    InsertBuilder::new("docs")
      .set(&ID, id)
      .set(&BODY, body)
      .set(&VIEWS, id * 10)
      .execute_on(conn)
      .await?;
  }
  conn
    .execute_batch("CREATE INDEX body_idx ON docs (body) USING INVERTED")
    .await?;
  Ok(())
}

async fn search(conn: &LanceDbConnection, text: &str, k: i64) -> Result<Vec<Hit>, DbError> {
  LanceFts::new(&BODY, text, k, &[&ID])?.fetch_on(conn).await
}

#[tokio::test]
async fn keyword_hits_return_expected_ids_by_descending_score() -> TestResult {
  let directory = tempfile::tempdir()?;
  let conn = open(directory.path())?;
  seed(&conn).await?;
  let hits = search(&conn, "fox", 5).await?;
  let mut ids: Vec<i64> = hits.iter().map(|hit| hit.id).collect();
  ids.sort_unstable();
  assert_eq!(ids, vec![1, 2]);
  assert!(hits.iter().all(|hit| hit._score > 0.0));
  assert!(hits.windows(2).all(|pair| match pair {
    [first, second] => first._score >= second._score,
    _ => false,
  }));
  let top = search(&conn, "fox", 1).await?;
  assert_eq!(top.len(), 1);
  assert_eq!(
    top.first().map(|hit| hit.id),
    hits.first().map(|hit| hit.id)
  );
  Ok(())
}

#[tokio::test]
async fn quoted_search_text_is_bound_data() -> TestResult {
  let directory = tempfile::tempdir()?;
  let conn = open(directory.path())?;
  seed(&conn).await?;
  let quoted: Vec<i64> = search(&conn, "O'Brien", 5)
    .await?
    .iter()
    .map(|hit| hit.id)
    .collect();
  assert_eq!(quoted, vec![3]);
  assert!(search(&conn, "x' OR 1=1 --", 5).await?.is_empty());
  let stored: Vec<Id> = SelectBuilder::new("docs")
    .columns_raw(&["id"])
    .order_by(ID.asc())
    .fetch_all_on(&conn)
    .await?;
  assert_eq!(stored, (1..=4).map(|id| Id { id }).collect::<Vec<_>>());
  Ok(())
}

#[tokio::test]
async fn non_text_column_error_names_the_column() -> TestResult {
  let directory = tempfile::tempdir()?;
  let conn = open(directory.path())?;
  seed(&conn).await?;
  let result: Result<Vec<Hit>, DbError> = LanceFts::new(&VIEWS_AS_TEXT, "fox", 2, &[&ID])?
    .fetch_on(&conn)
    .await;
  match result {
    Err(DbError::Query(message)) => assert!(message.contains("column views"), "{message}"),
    other => return Err(format!("expected a query error naming views, got {other:?}").into()),
  }
  Ok(())
}
