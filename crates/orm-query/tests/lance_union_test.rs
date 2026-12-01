//! Real Lance set operations: UNION vs UNION ALL rows, per-arm bind order,
//! and compound-wide ORDER BY / LIMIT.
#![cfg(feature = "lancedb")]

#[path = "fixtures/lance_update.rs"]
pub mod fixture;

use fixture::{open, TestResult};
use toolu_orm_connection::{DbConnection, DbError, LanceDbConnection};
use toolu_orm_core::{
  column::Integer,
  dialect::Dialect,
  expr::OrderBy,
  query_column::{Column, CommonOps},
  value::Value,
};
use toolu_orm_macros::FromRow;
use toolu_orm_query::{insert::InsertBuilder, select::SelectBuilder};

const ID: Column<Integer> = Column::new("union_items", "id");
const KIND: Column<Integer> = Column::new("union_items", "kind");
const SCORE: Column<Integer> = Column::new("union_items", "score");

#[derive(Debug, PartialEq, FromRow)]
struct Id {
  id: i64,
}

/// `kind = 7` matches ids 1, 2; `score = 50` matches ids 2, 3. Id 4
/// (`kind = 50`, `score = 7`) only matches when the two binds swap.
async fn seed(conn: &LanceDbConnection) -> TestResult {
  conn
    .execute_batch("CREATE TABLE union_items (id BIGINT, kind BIGINT, score BIGINT)")
    .await?;
  for (id, kind, score) in [(1_i64, 7_i64, 10_i64), (2, 7, 50), (3, 1, 50), (4, 50, 7)] {
    InsertBuilder::new("union_items")
      .set(&ID, id)
      .set(&KIND, kind)
      .set(&SCORE, score)
      .execute_on(conn)
      .await?;
  }
  Ok(())
}

fn arm(column: &Column<Integer>, value: i64) -> SelectBuilder {
  SelectBuilder::new("union_items")
    .columns_qualified(&[&ID])
    .filter(column.eq(value))
}

async fn ids(conn: &LanceDbConnection, query: SelectBuilder) -> Result<Vec<i64>, DbError> {
  let rows: Vec<Id> = query.fetch_all_on(conn).await?;
  Ok(rows.into_iter().map(|row| row.id).collect())
}

#[tokio::test]
async fn union_collapses_the_shared_row_and_union_all_keeps_it() -> TestResult {
  let directory = tempfile::tempdir()?;
  let conn = open(directory.path())?;
  seed(&conn).await?;

  let union = arm(&KIND, 7)
    .union(arm(&SCORE, 50))
    .order_by(OrderBy::alias_asc("id"));
  let union_all = arm(&KIND, 7)
    .union_all(arm(&SCORE, 50))
    .order_by(OrderBy::alias_asc("id"));

  assert_eq!(ids(&conn, union).await?, vec![1, 2, 3]);
  assert_eq!(ids(&conn, union_all).await?, vec![1, 2, 2, 3]);
  Ok(())
}

/// Each arm's value lands at its own position; swapping them selects id 4.
#[tokio::test]
async fn each_arm_reads_its_own_bind() -> TestResult {
  let directory = tempfile::tempdir()?;
  let conn = open(directory.path())?;
  seed(&conn).await?;

  let query = |kind: i64, score: i64| {
    arm(&KIND, kind)
      .union(arm(&SCORE, score))
      .order_by(OrderBy::alias_asc("id"))
  };
  let (sql, params) = query(7, 50).to_sql_for(Dialect::Lance);
  assert_eq!(
    sql,
    r#"SELECT "union_items"."id" FROM "union_items" WHERE "union_items"."kind" = ?1 "#.to_owned()
      + r#"UNION SELECT "union_items"."id" FROM "union_items" "#
      + r#"WHERE "union_items"."score" = ?2 ORDER BY "id" ASC"#
  );
  assert_eq!(params, vec![Value::Integer(7), Value::Integer(50)]);

  assert_eq!(ids(&conn, query(7, 50)).await?, vec![1, 2, 3]);
  assert_eq!(ids(&conn, query(50, 7)).await?, vec![4]);
  Ok(())
}

#[tokio::test]
async fn order_and_limit_bound_the_whole_compound() -> TestResult {
  let directory = tempfile::tempdir()?;
  let conn = open(directory.path())?;
  seed(&conn).await?;

  let top = arm(&KIND, 7)
    .union(arm(&SCORE, 50))
    .order_by(OrderBy::alias_desc("id"))
    .limit(2);
  assert_eq!(ids(&conn, top).await?, vec![3, 2]);
  Ok(())
}
