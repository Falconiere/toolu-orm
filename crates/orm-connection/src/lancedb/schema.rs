//! Schema-driven creation of one ordinary Lance table.

use toolu_orm_core::{
  column::{ColumnType, VectorElement},
  dialect::Dialect,
  sql::create_lance_table_sql,
  table::TableSchema,
};

use super::{namespace::LanceNamespace, sql::quoted_identifier};
use crate::{Capability, DbError, require_capabilities};

impl LanceNamespace {
  /// Create a facade-declared table in the selected Lance catalog.
  ///
  /// Every unsupported declaration is refused before a CREATE statement runs;
  /// an existing table is never adopted or replaced.
  ///
  /// # Errors
  /// Returns a capability refusal, a schema validation error, or DuckDB's
  /// creation diagnostic without changing an existing table.
  pub fn create_schema<T: TableSchema>(&self) -> Result<(), DbError> {
    let table = T::table_def();
    let table_name =
      quoted_identifier(&table.name).map_err(|error| DbError::Query(error.to_string()))?;
    if !table.kind.is_ordinary()
      || table.strict
      || table.fts5_sync.is_some()
      || table.row_security.is_some()
    {
      return Err(DbError::Query(
        "Lance requires an ordinary, non-STRICT table".into(),
      ));
    }
    if table.columns.is_empty() {
      return Err(DbError::Query(
        "Lance table must contain at least one column".into(),
      ));
    }
    if !table.primary_key.is_empty() {
      require_capabilities(Dialect::Lance, &[Capability::PrimaryKey])?;
    }
    if !table.foreign_keys.is_empty() {
      require_capabilities(Dialect::Lance, &[Capability::ForeignKey])?;
    }
    if !table.indexes.is_empty() {
      if table.indexes.iter().any(|index| index.unique) {
        require_capabilities(Dialect::Lance, &[Capability::UniqueIndex])?;
      }
      return Err(DbError::Query(
        "Lance indexes are created separately".into(),
      ));
    }
    let mut names: Vec<String> = Vec::with_capacity(table.columns.len());
    for column in &table.columns {
      quoted_identifier(&column.name).map_err(|error| DbError::Query(error.to_string()))?;
      let folded = column.name.to_ascii_lowercase();
      if names.contains(&folded) {
        return Err(DbError::Query(format!(
          "duplicate Lance column: {}",
          column.name
        )));
      }
      names.push(folded);
      if column.primary_key || column.autoincrement {
        require_capabilities(Dialect::Lance, &[Capability::PrimaryKey])?;
      }
      if column.unique {
        require_capabilities(Dialect::Lance, &[Capability::UniqueConstraint])?;
      }
      if column.not_null {
        require_capabilities(Dialect::Lance, &[Capability::NotNull])?;
      }
      if column.references.is_some() || column.on_delete.is_some() || column.on_update.is_some() {
        require_capabilities(Dialect::Lance, &[Capability::ForeignKey])?;
      }
      if column.check.is_some() {
        require_capabilities(Dialect::Lance, &[Capability::CheckConstraint])?;
      }
      if column.default.is_some() {
        return Err(DbError::Query(format!(
          "Lance does not apply declared defaults on omitted inserts: {}",
          column.name
        )));
      }
      match &column.column_type {
        ColumnType::Text
        | ColumnType::Varchar(_)
        | ColumnType::Char(_)
        | ColumnType::Integer
        | ColumnType::BigInt
        | ColumnType::SmallInt
        | ColumnType::Real
        | ColumnType::Blob
        | ColumnType::Boolean => {},
        ColumnType::Vector {
          element: VectorElement::Float,
          dim,
        } if *dim > 0 => {},
        unsupported @ (ColumnType::Uuid
        | ColumnType::Timestamp
        | ColumnType::Date
        | ColumnType::Time
        | ColumnType::Json
        | ColumnType::Serial
        | ColumnType::BigSerial
        | ColumnType::Jsonb
        | ColumnType::Numeric
        | ColumnType::Array(_)
        | ColumnType::Vector { .. }
        | _) => {
          return Err(DbError::Query(format!(
            "unsupported Lance column type or default for {}: {unsupported:?}",
            column.name
          )));
        },
      }
    }
    if self
      .list_tables()
      .map_err(|error| DbError::Query(error.to_string()))?
      .iter()
      .any(|name| name.eq_ignore_ascii_case(&table.name))
    {
      return Err(DbError::Query(format!(
        "Lance table already exists: {}",
        table.name
      )));
    }
    let catalog =
      quoted_identifier(&self.catalog).map_err(|error| DbError::Query(error.to_string()))?;
    let sql = create_lance_table_sql(&table);
    let prefix = format!("CREATE TABLE {table_name}");
    let tail = sql
      .strip_prefix(&prefix)
      .ok_or_else(|| DbError::Query("unexpected Lance CREATE SQL".into()))?;
    self
      .connection()
      .execute(
        &format!("CREATE TABLE {catalog}.main.{table_name}{tail}"),
        [],
      )
      .map_err(|error| DbError::Query(error.to_string()))?;
    Ok(())
  }
}
