//! A vec0 table created with sqlite-vec must fail clearly when reopened without it.

use std::process::Command;

use toolu_orm_connection::{rusqlite_impl::RusqliteConnection, DbConnection, DbError};
use toolu_orm_core::{
  column::{Text, Vector, VectorElement},
  dialect::Dialect,
  diff::Operation,
  error::DbCoreError,
  query_column::Column,
  row::FromRow,
  sql::generate_sql_for,
  vec0::{Vec0KeyType, Vec0Table},
  vector::L2TopK,
};
use toolu_orm_query::select::SelectBuilder;
use toolu_orm_sqlite_vec_register as sqlite_vec_register;

type TestResult = Result<(), Box<dyn std::error::Error>>;
const DB_PATH_ENV: &str = "TOOLU_ORM_MISSING_VEC0_DB_PATH";
const EMBEDDING: Column<Vector> = Column::new("memory_vec", "embedding");
const MEMORY_ID: Column<Text> = Column::new("memory_vec", "memory_id");

struct Hit;

impl FromRow for Hit {
  const REQUIRED_COLUMNS: &'static [&'static str] = &[];

  fn from_row(_: &rusqlite::Row<'_>) -> Result<Self, DbCoreError> {
    Ok(Self)
  }
}

#[tokio::test(flavor = "current_thread")]
async fn portable_top_k_reports_missing_sqlite_vec() -> TestResult {
  if let Ok(path) = std::env::var(DB_PATH_ENV) {
    sqlite_vec_register::register()?;
    let db = rusqlite::Connection::open(path)?;
    let table = Vec0Table::new("memory_vec")
      .primary_key("memory_id", Vec0KeyType::Text)
      .vector("embedding", VectorElement::Float, 4)
      .build_prevalidated();
    db.execute_batch(&generate_sql_for(
      &[Operation::CreateTable { table }],
      Dialect::Sqlite,
    ))?;
    return Ok(());
  }

  let dir = tempfile::tempdir()?;
  let path = dir.path().join("vec0.sqlite");
  let child = Command::new(std::env::current_exe()?)
    .arg("--exact")
    .arg("portable_top_k_reports_missing_sqlite_vec")
    .env(DB_PATH_ENV, &path)
    .output()?;
  assert!(
    child.status.success(),
    "vec0 seed failed: {}",
    String::from_utf8_lossy(&child.stderr)
  );

  let conn = RusqliteConnection::from_connection(rusqlite::Connection::open(path)?);
  let request = L2TopK::<4>::new(EMBEDDING, &[0.0, 0.0, 0.0, 0.0], 2, &[&MEMORY_ID])?;
  let error = SelectBuilder::from_l2_top_k(&request, conn.dialect())?
    .fetch_all_on::<Hit>(&conn)
    .await
    .err()
    .ok_or("unregistered sqlite-vec query unexpectedly succeeded")?;
  assert!(
    matches!(&error, DbError::Query(message) if message.contains("no such module: vec0")),
    "unexpected error: {error}"
  );
  Ok(())
}
