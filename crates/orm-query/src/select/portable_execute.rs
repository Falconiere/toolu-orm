//! Typed SELECT execution through the connection-selected dialect.

use toolu_orm_connection::{DbConnection, DbError};
use toolu_orm_core::{dialect::Dialect, row::FromRow};

use super::SelectBuilder;

impl SelectBuilder {
  /// Fetch every mapped row through the selected connection.
  ///
  /// # Errors
  ///
  /// Propagates query and row-decoding errors from the connection.
  pub async fn fetch_all_on<T: FromRow + Send + 'static>(
    &self,
    conn: &impl DbConnection,
  ) -> Result<Vec<T>, DbError> {
    let (sql, params) = self.to_sql_for(conn.dialect());
    conn.query_map(&sql, params).await
  }

  /// Fetch the first mapped row through the selected connection.
  ///
  /// # Errors
  ///
  /// Returns [`DbError::NotFound`] for an empty result; propagates query and
  /// row-decoding errors from the connection.
  pub async fn fetch_one_on<T: FromRow + Send + 'static>(
    &self,
    conn: &impl DbConnection,
  ) -> Result<T, DbError> {
    self
      .fetch_optional_on(conn)
      .await?
      .ok_or_else(|| DbError::NotFound {
        table: self.table_name().to_owned(),
      })
  }

  /// Fetch the first mapped row, or `None` when the query returns no row.
  /// Lance may decode a second row while working around its pinned extension's
  /// filtered `LIMIT 1` behavior.
  ///
  /// # Errors
  ///
  /// Propagates query and row-decoding errors from the connection.
  pub async fn fetch_optional_on<T: FromRow + Send + 'static>(
    &self,
    conn: &impl DbConnection,
  ) -> Result<Option<T>, DbError> {
    let dialect = conn.dialect();
    // shortcut: the pinned Lance extension drops filtered LIMIT 1 rows; remove when its plan is fixed.
    let (sql, params) = if dialect == Dialect::Lance && self.limit_val.unwrap_or(1) > 0 {
      self.to_sql_with_limit(dialect, Some(2))
    } else {
      self.to_first_row_sql_for(dialect)
    };
    Ok(conn.query_map(&sql, params).await?.into_iter().next())
  }
}
