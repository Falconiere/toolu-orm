use std::{error::Error, path::PathBuf, time::SystemTime};

use toolu_orm::{
  connection::{Capability, DbError, LanceConnection, LanceNamespace},
  core::{
    column::{ColumnDef, ColumnType, Integer, Text, VectorElement},
    dialect::Dialect,
    table::{TableDef, TableSchema},
  },
  table,
};

#[table(name = "items")]
pub struct Items {
  pub id: Integer,
  pub label: Text,
}

pub mod with_note {
  use toolu_orm::{
    core::column::{Integer, Text},
    table,
  };

  #[table(name = "items")]
  pub struct ItemsWithNote {
    pub id: Integer,
    pub label: Text,
    pub note: Text,
  }
}

pub mod with_required {
  use toolu_orm::{
    core::column::{Integer, Text},
    table,
  };

  #[table(name = "items")]
  pub struct ItemsWithRequired {
    pub id: Integer,
    pub label: Text,
    #[column(not_null)]
    pub required: Integer,
  }
}

use with_note::ItemsWithNote;
use with_required::ItemsWithRequired;

fn vector_table(dim: u32) -> TableDef {
  let mut table = Items::table_def();
  table.name = "vector_items".into();
  table.columns.push(ColumnDef {
    name: "embedding".into(),
    column_type: ColumnType::Vector {
      element: VectorElement::Float,
      dim,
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

struct VectorItems;

impl TableSchema for VectorItems {
  fn table_def() -> TableDef {
    vector_table(3)
  }
}

struct KeyedNoteItems;

impl TableSchema for KeyedNoteItems {
  fn table_def() -> TableDef {
    let mut table = ItemsWithNote::table_def();
    table.primary_key = vec!["note".into()];
    table
  }
}

struct WideVectorItems;

impl TableSchema for WideVectorItems {
  fn table_def() -> TableDef {
    vector_table(4)
  }
}

fn temp_directory(label: &str) -> Result<PathBuf, Box<dyn Error>> {
  let nonce = SystemTime::now()
    .duration_since(SystemTime::UNIX_EPOCH)?
    .as_nanos();
  let directory =
    std::env::temp_dir().join(format!("toolu-180-{label}-{}-{nonce}", std::process::id()));
  std::fs::create_dir(&directory)?;
  Ok(directory)
}

fn open(directory: &PathBuf) -> Result<LanceNamespace, Box<dyn Error>> {
  let extension =
    std::env::var_os("LANCE_EXTENSION_PATH").ok_or("LANCE_EXTENSION_PATH required")?;
  Ok(LanceConnection::open(&extension)?.attach(directory, "data")?)
}

fn columns(namespace: &LanceNamespace, table: &str) -> Result<Vec<String>, Box<dyn Error>> {
  let mut statement = namespace
    .connection()
    .prepare(&format!("DESCRIBE data.main.{table}"))?;
  let names = statement
    .query_map([], |row| row.get::<_, String>(0))?
    .collect::<Result<Vec<String>, _>>()?;
  Ok(names)
}

#[test]
fn facade_alter_adds_renames_and_drops_columns_on_real_lance() -> Result<(), Box<dyn Error>> {
  let directory = temp_directory("alter")?;
  {
    let namespace = open(&directory)?;
    namespace.create_schema::<Items>()?;
    namespace
      .connection()
      .execute_batch("INSERT INTO items VALUES (7, 'one')")?;
    namespace.add_column::<ItemsWithNote>("note")?;
    let error = namespace
      .add_column::<ItemsWithRequired>("required")
      .err()
      .ok_or("NOT NULL column was accepted")?;
    assert!(matches!(
      error,
      DbError::UnsupportedCapability {
        backend: Dialect::Lance,
        capability: Capability::NotNull
      }
    ));
    assert!(matches!(
      namespace.add_column::<ItemsWithNote>("note"),
      Err(DbError::Query(_))
    ));
  }
  {
    let namespace = open(&directory)?;
    assert_eq!(columns(&namespace, "items")?, ["id", "label", "note"]);
    let old_note: Option<String> =
      namespace
        .connection()
        .query_row("SELECT note FROM items WHERE id = 7", [], |row| row.get(0))?;
    assert_eq!(old_note, None);
    namespace
      .connection()
      .execute_batch("INSERT INTO items VALUES (8, 'two', 'kept')")?;
    assert!(matches!(
      namespace.rename_column("items", "note", "label"),
      Err(DbError::Query(_))
    ));
    namespace.rename_column("items", "note", "memo")?;
    assert!(matches!(
      namespace.drop_column("items", "absent"),
      Err(DbError::Query(_))
    ));
  }
  {
    let namespace = open(&directory)?;
    let memo: String =
      namespace
        .connection()
        .query_row("SELECT memo FROM items WHERE id = 8", [], |row| row.get(0))?;
    assert_eq!(memo, "kept");
    namespace.drop_column("items", "memo")?;
  }
  let namespace = open(&directory)?;
  assert_eq!(columns(&namespace, "items")?, ["id", "label"]);
  let label: String =
    namespace
      .connection()
      .query_row("SELECT label FROM items WHERE id = 7", [], |row| row.get(0))?;
  assert_eq!(label, "one");
  drop(namespace);
  std::fs::remove_dir_all(directory)?;
  Ok(())
}

#[test]
fn facade_alter_refuses_vector_dimension_change() -> Result<(), Box<dyn Error>> {
  let directory = temp_directory("dimension")?;
  {
    let namespace = open(&directory)?;
    namespace.create_schema::<VectorItems>()?;
    namespace
      .connection()
      .execute_batch("INSERT INTO vector_items VALUES (8, 'vector', [1.0, 2.0, 3.0])")?;
    let error = namespace
      .add_column::<WideVectorItems>("embedding")
      .err()
      .ok_or("dimension change was accepted")?;
    let DbError::Query(message) = error else {
      return Err(format!("unexpected error: {error:?}").into());
    };
    assert!(message.contains("add a new column, copy values with UPDATE"));
  }
  let namespace = open(&directory)?;
  let (kind, vector): (String, String) = namespace.connection().query_row(
    "SELECT typeof(embedding), CAST(embedding AS VARCHAR) FROM vector_items WHERE id = 8",
    [],
    |row| Ok((row.get(0)?, row.get(1)?)),
  )?;
  assert_eq!(kind, "FLOAT[3]");
  assert_eq!(vector, "[1.0, 2.0, 3.0]");
  drop(namespace);
  std::fs::remove_dir_all(directory)?;
  Ok(())
}

#[test]
fn facade_alter_targets_attached_catalog_after_use_changes() -> Result<(), Box<dyn Error>> {
  let directory = temp_directory("catalog")?;
  let namespace = open(&directory)?;
  namespace.create_schema::<Items>()?;
  namespace.connection().execute_batch("USE memory")?;
  assert!(matches!(
    namespace.add_column::<KeyedNoteItems>("note"),
    Err(DbError::UnsupportedCapability {
      capability: Capability::PrimaryKey,
      ..
    })
  ));
  assert_eq!(columns(&namespace, "items")?, ["id", "label"]);
  namespace.add_column::<ItemsWithNote>("note")?;
  assert_eq!(columns(&namespace, "items")?, ["id", "label", "note"]);
  drop(namespace);
  std::fs::remove_dir_all(directory)?;
  Ok(())
}
