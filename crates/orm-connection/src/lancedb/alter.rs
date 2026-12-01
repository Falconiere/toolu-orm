//! Validated column additions, renames, and drops on an existing Lance table.
//!
//! The pinned extension rejects in-place type changes with a cast error, so an
//! existing column is never re-added under a new type: every refusal happens
//! before any ALTER runs and leaves rows and columns unchanged.

use toolu_orm_core::{dialect::Dialect, sql::add_lance_column_sql_in_catalog, table::TableSchema};

use super::{column_rules::check_lance_column, namespace::LanceNamespace, sql::quoted_identifier};
use crate::{Capability, DbError, require_capabilities};

impl LanceNamespace {
  /// Add the nullable column `column` declared by `T` to its existing table.
  ///
  /// Existing rows read the new column as NULL.
  ///
  /// # Errors
  /// Returns a capability refusal or a validation error before mutation when
  /// `T` does not declare `column`, the table is absent, the declaration is
  /// unsupported (including a table-level key or index covering `column`), or
  /// the name already exists. Changing an existing column's
  /// type or vector dimension requires the replacement-column workflow: add a
  /// new column, copy values with UPDATE, drop the old column, then rename.
  pub fn add_column<T: TableSchema>(&self, column: &str) -> Result<(), DbError> {
    let table = T::table_def();
    let definition = table
      .columns
      .iter()
      .find(|candidate| candidate.name == column)
      .ok_or_else(|| {
        DbError::Query(format!("column {column} is not declared on {}", table.name))
      })?;
    check_lance_column(definition)?;
    if table.primary_key.iter().any(|name| name == column) {
      require_capabilities(Dialect::Lance, &[Capability::PrimaryKey])?;
    }
    if table
      .foreign_keys
      .iter()
      .any(|key| key.columns.iter().any(|name| name == column))
    {
      require_capabilities(Dialect::Lance, &[Capability::ForeignKey])?;
    }
    let indexes: Vec<_> = table
      .indexes
      .iter()
      .filter(|index| index.columns.iter().any(|part| part.name == column))
      .collect();
    if indexes.iter().any(|index| index.unique) {
      require_capabilities(Dialect::Lance, &[Capability::UniqueIndex])?;
    }
    if !indexes.is_empty() {
      return Err(DbError::Query(
        "Lance indexes are created separately".into(),
      ));
    }
    if self.has_column(&table.name, column)? {
      return Err(DbError::Query(format!(
        "Lance column already exists: {column}; to change its type or vector dimension, add a \
         new column, copy values with UPDATE, drop the old column, then rename the new one"
      )));
    }
    self
      .connection()
      .execute(
        &add_lance_column_sql_in_catalog(&table.name, definition, &self.catalog),
        [],
      )
      .map_err(|error| DbError::Query(error.to_string()))?;
    Ok(())
  }

  /// Rename one existing column of an existing table.
  ///
  /// # Errors
  /// Returns a validation error before mutation when an identifier is invalid,
  /// the table or `old` column is absent, or `new` already exists.
  pub fn rename_column(&self, table: &str, old: &str, new: &str) -> Result<(), DbError> {
    let target = quoted_identifier(new).map_err(|error| DbError::Query(error.to_string()))?;
    if !self.has_column(table, old)? {
      return Err(DbError::Query(format!("Lance column not found: {old}")));
    }
    if self.has_column(table, new)? {
      return Err(DbError::Query(format!(
        "Lance column already exists: {new}"
      )));
    }
    let sql = format!(
      "ALTER TABLE {} RENAME COLUMN {} TO {target}",
      self.table_target(table)?,
      quoted_identifier(old).map_err(|error| DbError::Query(error.to_string()))?
    );
    self
      .connection()
      .execute(&sql, [])
      .map_err(|error| DbError::Query(error.to_string()))?;
    Ok(())
  }

  /// Drop one existing column, keeping at least one column in the table.
  ///
  /// # Errors
  /// Returns a validation error before mutation when an identifier is invalid,
  /// the table or column is absent, or it is the table's only column.
  pub fn drop_column(&self, table: &str, column: &str) -> Result<(), DbError> {
    let columns = self.column_names(table)?;
    if !columns.iter().any(|name| name.eq_ignore_ascii_case(column)) {
      return Err(DbError::Query(format!("Lance column not found: {column}")));
    }
    if columns.len() < 2 {
      return Err(DbError::Query(format!(
        "Lance table must keep at least one column: {table}"
      )));
    }
    let sql = format!(
      "ALTER TABLE {} DROP COLUMN {}",
      self.table_target(table)?,
      quoted_identifier(column).map_err(|error| DbError::Query(error.to_string()))?
    );
    self
      .connection()
      .execute(&sql, [])
      .map_err(|error| DbError::Query(error.to_string()))?;
    Ok(())
  }

  fn has_column(&self, table: &str, column: &str) -> Result<bool, DbError> {
    quoted_identifier(column).map_err(|error| DbError::Query(error.to_string()))?;
    Ok(
      self
        .column_names(table)?
        .iter()
        .any(|name| name.eq_ignore_ascii_case(column)),
    )
  }

  fn column_names(&self, table: &str) -> Result<Vec<String>, DbError> {
    let target = self.table_target(table)?;
    if !self
      .has_table(table)
      .map_err(|error| DbError::Query(error.to_string()))?
    {
      return Err(DbError::Query(format!("Lance table not found: {table}")));
    }
    let mut statement = self
      .connection()
      .prepare(&format!("DESCRIBE {target}"))
      .map_err(|error| DbError::Query(error.to_string()))?;
    let rows = statement
      .query_map([], |row| row.get::<_, String>(0))
      .map_err(|error| DbError::Query(error.to_string()))?;
    rows
      .collect::<duckdb::Result<Vec<String>>>()
      .map_err(|error| DbError::Query(error.to_string()))
  }

  fn table_target(&self, table: &str) -> Result<String, DbError> {
    Ok(format!(
      "{}.main.{}",
      quoted_identifier(&self.catalog).map_err(|error| DbError::Query(error.to_string()))?,
      quoted_identifier(table).map_err(|error| DbError::Query(error.to_string()))?
    ))
  }
}
