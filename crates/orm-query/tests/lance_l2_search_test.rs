//! Real unindexed Lance L2 search returns the two nearest seeded rows.
#![cfg(feature = "lancedb")]

use toolu_orm_connection::{DbConnection, LanceConnection, LanceDbConnection};
use toolu_orm_core::{
  column::{Integer, Vector},
  error::DbCoreError,
  query_column::Column,
  row::{FromRow, LanceRow},
  vector::{L2Hit, L2TopK},
};
type TestResult = Result<(), Box<dyn std::error::Error>>;

fn render(request: &L2TopK<2>) -> Result<String, DbCoreError> {
  toolu_orm_query::select::lance_l2_top_k_sql(request)
}

const EXACT_SEARCH_SQL: &str = concat!(
  r#"SELECT "id", "_distance" AS "distance" FROM "#,
  r#"lance_vector_search('data.main.items', 'embedding', [0,0]::FLOAT[2], "#,
  r#"k = 2, use_index = false) ORDER BY "_distance" ASC"#
);

struct Hit {
  id: i64,
  distance: f64,
}

impl FromRow for Hit {
  const REQUIRED_COLUMNS: &'static [&'static str] = &["id", "distance"];

  fn from_lance_row(row: &LanceRow) -> Result<Self, DbCoreError> {
    Ok(Self {
      id: row.get_typed("id")?,
      distance: row.get_typed("distance")?,
    })
  }
}

fn open(directory: &std::path::Path) -> Result<LanceDbConnection, Box<dyn std::error::Error>> {
  let extension =
    std::env::var_os("LANCE_EXTENSION_PATH").ok_or("LANCE_EXTENSION_PATH required")?;
  Ok(LanceDbConnection::from_namespace(
    LanceConnection::open(extension)?.attach(directory, "data")?,
  ))
}

#[tokio::test]
async fn unindexed_top_k_returns_nearest_ids_and_distances() -> TestResult {
  let directory = tempfile::tempdir()?;
  let conn = open(directory.path())?;
  conn
    .execute_batch(
      "CREATE TABLE data.main.items (id BIGINT, embedding FLOAT[2]);
       INSERT INTO data.main.items VALUES (1, [0.0, 0.0]), (2, [1.0, 0.0]), (3, [2.0, 0.0])",
    )
    .await?;
  let embedding = Column::<Vector>::new("data.main.items", "embedding");
  let id = Column::<Integer>::new("data.main.items", "id");
  let request = L2TopK::<2>::new(embedding, &[0.0_f32, 0.0_f32], 2, &[&id])?;
  let sql = render(&request)?;
  assert_eq!(sql, EXACT_SEARCH_SQL);
  let rows: Vec<Hit> = conn.query_map(&sql, vec![]).await?;
  let mut hits = Vec::new();
  for hit in &rows {
    let wrapped = L2Hit::new(hit.id, hit.distance)?;
    hits.push((hit.id, wrapped.distance()));
  }
  assert_eq!(hits, vec![(1_i64, 0.0_f64), (2, 1.0)]);
  assert!(rows.iter().all(|hit| hit.id != 3));
  Ok(())
}
