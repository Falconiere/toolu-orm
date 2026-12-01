//! Real Lance grouped aggregates: bound WHERE, bound HAVING, ORDER BY, empty.
#![cfg(feature = "lancedb")]

#[path = "fixtures/lance_update.rs"]
pub mod fixture;

use fixture::{open, TestResult};
use toolu_orm_connection::{DbConnection, DbError, LanceDbConnection};
use toolu_orm_core::{
  column::Integer,
  expr::Scalar,
  query_column::{Column, NumericOps},
};
use toolu_orm_macros::FromRow;
use toolu_orm_query::{insert::InsertBuilder, select::SelectBuilder};

const ID: Column<Integer> = Column::new("group_items", "id");
const GROUP: Column<Integer> = Column::new("group_items", "group_id");
const SCORE: Column<Integer> = Column::new("group_items", "score");

#[derive(Debug, PartialEq, FromRow)]
struct GroupCount {
  group_id: i64,
  n: i64,
}

/// Group 1 scores 10/20/30, group 2 10/20, group 3 10/1.
async fn seed(conn: &LanceDbConnection) -> TestResult {
  conn
    .execute_batch("CREATE TABLE group_items (id BIGINT, group_id BIGINT, score BIGINT)")
    .await?;
  for (id, group, score) in [
    (1_i64, 1_i64, 10_i64),
    (2, 1, 20),
    (3, 1, 30),
    (4, 2, 10),
    (5, 2, 20),
    (6, 3, 10),
    (7, 3, 1),
  ] {
    InsertBuilder::new("group_items")
      .set(&ID, id)
      .set(&GROUP, group)
      .set(&SCORE, score)
      .execute_on(conn)
      .await?;
  }
  Ok(())
}

async fn groups_over(
  conn: &LanceDbConnection,
  min_score: i64,
  min_rows: i64,
) -> Result<Vec<GroupCount>, DbError> {
  SelectBuilder::new("group_items")
    .columns_qualified(&[&GROUP])
    .column_scalar(Scalar::count_star(), "n")
    .filter(SCORE.gt(min_score))
    .group_by(&GROUP)
    .having(Scalar::count_star().gt(Scalar::bind(min_rows)))
    .order_by(GROUP.desc())
    .fetch_all_on(conn)
    .await
}

/// `score > 5` drops group 3's second row, so group 3 surviving
/// `COUNT(*) > 1` would mean the WHERE bind was lost or misnumbered.
#[tokio::test]
async fn bound_having_returns_counted_groups_in_order() -> TestResult {
  let directory = tempfile::tempdir()?;
  let conn = open(directory.path())?;
  seed(&conn).await?;

  assert_eq!(
    groups_over(&conn, 5, 1).await?,
    vec![
      GroupCount { group_id: 2, n: 2 },
      GroupCount { group_id: 1, n: 3 },
    ]
  );
  Ok(())
}

#[tokio::test]
async fn having_that_no_group_passes_returns_empty() -> TestResult {
  let directory = tempfile::tempdir()?;
  let conn = open(directory.path())?;
  seed(&conn).await?;

  assert!(groups_over(&conn, 5, 10).await?.is_empty());
  Ok(())
}
