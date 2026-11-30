//! Shared typed reads compile with the facade as this crate's only dependency.

use toolu_orm::{
  connection::{DbConnection, DbError},
  core::{
    column::{Integer, Text},
    query_column::{Column, CommonOps},
  },
  query::select::SelectBuilder,
  FromRow,
};

#[derive(FromRow)]
pub struct Item {
  id: i64,
  label: String,
}

/// Read a typed row with only facade imports.
///
/// # Errors
///
/// Propagates query and row-decoding failures from the selected connection.
pub async fn read(conn: &impl DbConnection, label: &str) -> Result<Vec<Item>, DbError> {
  let id: Column<Integer> = Column::new("items", "id");
  let item_label: Column<Text> = Column::new("items", "label");
  SelectBuilder::new("items")
    .columns_raw(&["id", "label"])
    .filter(id.eq(7_i64))
    .filter(item_label.eq(label))
    .fetch_all_on(conn)
    .await
}

#[test]
fn shared_read_compiles_with_facade_only() {
  let item = Item {
    id: 7,
    label: "seven".to_owned(),
  };
  assert_eq!(item.id, 7);
  assert_eq!(item.label, "seven");
}
