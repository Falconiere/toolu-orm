use std::{error::Error, time::SystemTime};

use toolu_orm::{
  connection::{Capability, DbConnectionBlocking, DbError, LanceConnection, LanceDbConnection},
  core::{
    column::{Blob, Boolean, ColumnDef, ColumnType, Integer, Real, Text, Uuid, VectorElement},
    dialect::Dialect,
    table::{TableDef, TableSchema},
    value::Value,
  },
  table, FromRow,
};

#[table(name = "items")]
pub struct Items {
  pub id: Integer,
  pub label: Text,
  pub score: Real,
  pub payload: Blob,
  pub active: Boolean,
}

#[table(name = "pk_items")]
pub struct PkItems {
  #[column(primary_key)]
  pub id: Integer,
}

#[table(name = "unique_items")]
pub struct UniqueItems {
  #[column(unique)]
  pub id: Integer,
}

#[table(name = "required_items")]
pub struct RequiredItems {
  #[column(not_null)]
  pub id: Integer,
}

#[table(name = "uuid_items")]
pub struct UuidItems {
  pub id: Uuid,
}

#[table(name = "default_items")]
pub struct DefaultItems {
  #[column(default = "7")]
  pub id: Integer,
}

struct VectorItems;

impl TableSchema for VectorItems {
  fn table_def() -> TableDef {
    let mut table = Items::table_def();
    table.name = "vector_items".into();
    table.columns.push(ColumnDef {
      name: "embedding".into(),
      column_type: ColumnType::Vector {
        element: VectorElement::Float,
        dim: 3,
      },
      primary_key: false,
      not_null: false,
      default: None,
      unique: false,
      references: None,
      on_delete: None,
      on_update: None,
      check: None,
      unindexed: false,
      autoincrement: false,
    });
    table
  }
}

#[derive(Debug, FromRow)]
struct ItemRow {
  id: i64,
}

#[test]
fn facade_schema_creates_and_reopens_real_lance_tables() -> Result<(), Box<dyn Error>> {
  let nonce = SystemTime::now()
    .duration_since(SystemTime::UNIX_EPOCH)?
    .as_nanos();
  let directory = std::env::temp_dir().join(format!("toolu-153-{}-{nonce}", std::process::id()));
  std::fs::create_dir(&directory)?;
  let extension =
    std::env::var_os("LANCE_EXTENSION_PATH").ok_or("LANCE_EXTENSION_PATH required")?;
  {
    let namespace = LanceConnection::open(&extension)?.attach(&directory, "data")?;
    namespace.create_schema::<Items>()?;
    namespace.create_schema::<VectorItems>()?;
    let conn = LanceDbConnection::from_namespace(namespace);
    DbConnectionBlocking::execute_batch(
      &conn,
      "INSERT INTO items (id, label, score, payload, active) VALUES (7, 'one', 0.5, NULL, TRUE); \
       INSERT INTO vector_items (id, label, score, payload, active, embedding) \
       VALUES (8, 'vector', 1.0, NULL, FALSE, [1.0, 2.0, 3.0])",
    )?;
  }
  {
    let namespace = LanceConnection::open(&extension)?.attach(&directory, "data")?;
    let error = namespace
      .create_schema::<PkItems>()
      .err()
      .ok_or("PK was accepted")?;
    assert!(matches!(
      error,
      DbError::UnsupportedCapability {
        backend: Dialect::Lance,
        capability: Capability::PrimaryKey
      }
    ));
    let error = namespace
      .create_schema::<UniqueItems>()
      .err()
      .ok_or("UNIQUE was accepted")?;
    assert!(matches!(
      error,
      DbError::UnsupportedCapability {
        backend: Dialect::Lance,
        capability: Capability::UniqueConstraint
      }
    ));
    let error = namespace
      .create_schema::<RequiredItems>()
      .err()
      .ok_or("NOT NULL was accepted")?;
    assert!(matches!(
      error,
      DbError::UnsupportedCapability {
        backend: Dialect::Lance,
        capability: Capability::NotNull
      }
    ));
    assert!(matches!(
      namespace.create_schema::<UuidItems>(),
      Err(DbError::Query(_))
    ));
    assert!(matches!(
      namespace.create_schema::<DefaultItems>(),
      Err(DbError::Query(_))
    ));
    assert!(!namespace.list_tables()?.contains(&"pk_items".to_owned()));
    assert!(!namespace
      .list_tables()?
      .contains(&"unique_items".to_owned()));
    assert!(!namespace
      .list_tables()?
      .contains(&"required_items".to_owned()));
    assert!(!namespace.list_tables()?.contains(&"uuid_items".to_owned()));
    assert!(!namespace
      .list_tables()?
      .contains(&"default_items".to_owned()));
    assert!(namespace.create_schema::<Items>().is_err());
    let conn = LanceDbConnection::from_namespace(namespace);
    let (sql, params) = Items::select()
      .columns_typed(&[&items::id])
      .to_sql_for(Dialect::Lance);
    let rows: Vec<ItemRow> = DbConnectionBlocking::query_map(&conn, &sql, params)?;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows.first().ok_or("missing row")?.id, 7);
    let vectors: Vec<ItemRow> = DbConnectionBlocking::query_map(
      &conn,
      "SELECT id FROM vector_items WHERE id = ?1",
      vec![Value::Integer(8)],
    )?;
    assert_eq!(vectors.first().ok_or("missing vector row")?.id, 8);
  }
  std::fs::remove_dir_all(directory)?;
  Ok(())
}

#[test]
fn facade_schema_creates_in_attached_catalog_after_use_changes() -> Result<(), Box<dyn Error>> {
  let nonce = SystemTime::now()
    .duration_since(SystemTime::UNIX_EPOCH)?
    .as_nanos();
  let directory =
    std::env::temp_dir().join(format!("toolu-153-catalog-{}-{nonce}", std::process::id()));
  std::fs::create_dir(&directory)?;
  let extension =
    std::env::var_os("LANCE_EXTENSION_PATH").ok_or("LANCE_EXTENSION_PATH required")?;
  let namespace = LanceConnection::open(&extension)?.attach(&directory, "data")?;
  namespace.connection().execute_batch("USE memory")?;
  namespace.create_schema::<Items>()?;
  assert!(namespace.list_tables()?.contains(&"items".to_owned()));
  assert!(namespace
    .connection()
    .query_row("SELECT COUNT(*) FROM memory.main.items", [], |row| row
      .get::<_, i64>(0))
    .is_err());
  drop(namespace);
  std::fs::remove_dir_all(directory)?;
  Ok(())
}
