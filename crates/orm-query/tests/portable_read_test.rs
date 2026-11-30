//! The same typed, bound SELECT through real selected sessions.
#![cfg(any(
  feature = "rusqlite",
  feature = "libsql",
  feature = "postgres",
  feature = "lancedb"
))]

use toolu_orm_connection::{DbConnection, DbError};
use toolu_orm_core::{
  column::{Integer, Text},
  query_column::{Column, CommonOps},
};
use toolu_orm_macros::FromRow;
use toolu_orm_query::{insert::InsertBuilder, select::SelectBuilder};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const ID: Column<Integer> = Column::new("portable_read_items", "id");
const LABEL: Column<Text> = Column::new("portable_read_items", "label");
const PAYLOAD: &str = "O'Brien ?1 $2; -- 東京";

#[derive(Debug, PartialEq, FromRow)]
struct Item {
  id: i64,
  label: String,
}

async fn read_items(conn: &impl DbConnection, label: &str) -> Result<Vec<Item>, DbError> {
  SelectBuilder::new("portable_read_items")
    .columns_raw(&["id", "label"])
    .filter(LABEL.eq(label))
    .fetch_all_on(conn)
    .await
}

async fn read_page(conn: &impl DbConnection, label: &str) -> Result<Vec<Item>, DbError> {
  SelectBuilder::new("portable_read_items")
    .columns_qualified(&[&ID, &LABEL])
    .filter(LABEL.eq(label))
    .order_by(ID.asc())
    .limit(2)
    .offset(1)
    .fetch_all_on(conn)
    .await
}

async fn assert_filtered_reads(conn: &impl DbConnection) -> TestResult {
  assert_eq!(
    read_page(conn, PAYLOAD).await?,
    vec![
      Item {
        id: 3,
        label: PAYLOAD.to_owned(),
      },
      Item {
        id: 4,
        label: PAYLOAD.to_owned(),
      },
    ]
  );
  assert!(read_page(conn, "missing").await?.is_empty());
  assert!(read_items(conn, "missing").await?.is_empty());
  Ok(())
}

async fn seed(conn: &impl DbConnection) -> TestResult {
  conn
    .execute_batch("CREATE TABLE portable_read_items (id BIGINT, label VARCHAR)")
    .await?;
  for (id, label) in [
    (1_i64, "other"),
    (2, PAYLOAD),
    (3, PAYLOAD),
    (4, PAYLOAD),
    (5, PAYLOAD),
  ] {
    assert_eq!(
      InsertBuilder::new("portable_read_items")
        .set(&ID, id)
        .set(&LABEL, label)
        .execute_on(conn)
        .await?,
      1
    );
  }
  Ok(())
}

async fn reads(conn: &impl DbConnection) -> TestResult {
  seed(conn).await?;
  let mut rows = read_items(conn, PAYLOAD).await?;
  rows.sort_by_key(|row| row.id);
  assert_eq!(
    rows,
    vec![
      Item {
        id: 2,
        label: PAYLOAD.to_owned(),
      },
      Item {
        id: 3,
        label: PAYLOAD.to_owned(),
      },
      Item {
        id: 4,
        label: PAYLOAD.to_owned(),
      },
      Item {
        id: 5,
        label: PAYLOAD.to_owned(),
      },
    ]
  );
  assert_filtered_reads(conn).await?;
  assert_eq!(
    SelectBuilder::new("portable_read_items")
      .columns_raw(&["id", "label"])
      .filter(ID.eq(2_i64))
      .fetch_one_on::<Item>(conn)
      .await?,
    Item {
      id: 2,
      label: PAYLOAD.to_owned(),
    }
  );
  assert!(SelectBuilder::new("portable_read_items")
    .columns_raw(&["id", "label"])
    .filter(ID.eq(99_i64))
    .fetch_optional_on::<Item>(conn)
    .await?
    .is_none());
  assert!(SelectBuilder::new("portable_read_items")
    .columns_raw(&["id", "label"])
    .filter(ID.eq(2_i64))
    .limit(0)
    .fetch_optional_on::<Item>(conn)
    .await?
    .is_none());
  assert!(matches!(
    SelectBuilder::new("portable_read_items")
      .columns_raw(&["id", "label"])
      .filter(ID.eq(99_i64))
      .fetch_one_on::<Item>(conn)
      .await,
    Err(DbError::NotFound { table }) if table == "portable_read_items"
  ));
  assert!(matches!(
    SelectBuilder::new("missing_portable_read_items")
      .columns_raw(&["id", "label"])
      .fetch_all_on::<Item>(conn)
      .await,
    Err(DbError::Query(message)) if !message.is_empty()
  ));
  Ok(())
}

#[cfg(feature = "rusqlite")]
#[tokio::test]
async fn rusqlite_bound_reads_and_empty_rows() -> TestResult {
  #[cfg(feature = "sqlite-vec")]
  toolu_orm_sqlite_vec_register::register()?;
  let raw = rusqlite::Connection::open_in_memory()?;
  let conn = toolu_orm_connection::RusqliteConnection::from_connection(raw);
  reads(&conn).await
}

#[cfg(feature = "libsql")]
#[tokio::test]
async fn libsql_bound_reads_and_empty_rows() -> TestResult {
  let db = toolu_orm_connection::Database::init_local(":memory:").await?;
  let conn = db.connect()?;
  reads(&conn).await
}

#[cfg(all(feature = "postgres", not(feature = "lancedb")))]
#[tokio::test]
async fn postgres_bound_reads_and_empty_rows() -> TestResult {
  use toolu_orm_connection::{PgConfig, PgDatabase};

  let db = PgDatabase::init(&PgConfig::for_test("toolu")).await?;
  let conn = db.connect().await?;
  let schema = format!("portable_reads_162_{}", std::process::id());
  conn
    .execute_batch(&format!(
      "DROP SCHEMA IF EXISTS {schema} CASCADE; CREATE SCHEMA {schema}; SET search_path TO {schema}"
    ))
    .await?;
  let result = reads(&conn).await;
  conn
    .execute_batch(&format!("DROP SCHEMA {schema} CASCADE"))
    .await?;
  result
}

#[cfg(feature = "lancedb")]
#[tokio::test]
async fn lance_bound_reads_and_empty_rows() -> TestResult {
  use toolu_orm_connection::{LanceConnection, LanceDbConnection};

  let extension =
    std::env::var_os("LANCE_EXTENSION_PATH").ok_or("LANCE_EXTENSION_PATH required")?;
  let directory = tempfile::tempdir()?;
  let conn = LanceDbConnection::from_namespace(
    LanceConnection::open(extension)?.attach(directory.path(), "data")?,
  );
  reads(&conn).await
}
