use toolu_orm_core::{
  column::{ColumnDef, ColumnType, VectorElement},
  dialect::Dialect,
  diff::Operation,
  sql::{
    add_lance_column_sql_in_catalog, create_lance_table_sql, create_lance_table_sql_in_catalog,
    generate_sql_for,
  },
  table::{TableDef, TableKind},
};

fn column(name: &str, column_type: ColumnType) -> ColumnDef {
  ColumnDef {
    name: name.into(),
    column_type,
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
  }
}

#[test]
fn lance_create_table_maps_portable_columns() {
  let table = TableDef {
    name: "items".into(),
    columns: vec![
      column("id", ColumnType::Integer),
      column("label", ColumnType::Text),
      column("score", ColumnType::Real),
      column("payload", ColumnType::Blob),
      column("active", ColumnType::Boolean),
      column(
        "embedding",
        ColumnType::Vector {
          element: VectorElement::Float,
          dim: 3,
        },
      ),
    ],
    indexes: vec![],
    primary_key: vec![],
    foreign_keys: vec![],
    strict: false,
    kind: TableKind::Ordinary,
    fts5_sync: None,
    row_security: None,
  };

  assert_eq!(
    create_lance_table_sql(&table),
    "CREATE TABLE \"items\" (\n    \"id\" BIGINT,\n    \"label\" VARCHAR,\n    \"score\" DOUBLE,\n    \"payload\" BLOB,\n    \"active\" BOOLEAN,\n    \"embedding\" FLOAT[3]\n);"
  );
  assert_eq!(
    create_lance_table_sql_in_catalog(&table, "data"),
    "CREATE TABLE \"data\".main.\"items\" (\n    \"id\" BIGINT,\n    \"label\" VARCHAR,\n    \"score\" DOUBLE,\n    \"payload\" BLOB,\n    \"active\" BOOLEAN,\n    \"embedding\" FLOAT[3]\n);"
  );
  let mut quoted = table.clone();
  quoted.name = "it\"ems".into();
  quoted.columns.truncate(1);
  assert_eq!(
    create_lance_table_sql_in_catalog(&quoted, "da\"ta"),
    "CREATE TABLE \"da\"\"ta\".main.\"it\"\"ems\" (\n    \"id\" BIGINT\n);"
  );
  assert_eq!(
    generate_sql_for(&[Operation::CreateTable { table }], Dialect::Lance),
    "-- Lance migration SQL is unsupported; see issue #181"
  );
}

#[test]
fn lance_add_column_renders_catalog_target() {
  assert_eq!(
    add_lance_column_sql_in_catalog("items", &column("note", ColumnType::Text), "data"),
    "ALTER TABLE \"data\".main.\"items\" ADD COLUMN \"note\" VARCHAR;"
  );
  let vector = column(
    "embedding",
    ColumnType::Vector {
      element: VectorElement::Float,
      dim: 4,
    },
  );
  assert_eq!(
    add_lance_column_sql_in_catalog("it\"ems", &vector, "da\"ta"),
    "ALTER TABLE \"da\"\"ta\".main.\"it\"\"ems\" ADD COLUMN \"embedding\" FLOAT[4];"
  );
}
