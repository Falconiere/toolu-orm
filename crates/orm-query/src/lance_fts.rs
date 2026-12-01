//! Bound Lance full-text search through the `lance_fts` table function.

use toolu_orm_connection::{DbConnection, DbError};
use toolu_orm_core::{
  alias::quote_ident,
  column::Text,
  error::DbCoreError,
  query_column::{Column, ColumnRef},
  row::FromRow,
  value::Value,
};

/// One keyword search over a Lance text column, best hits first.
///
/// Rows carry the projected columns plus Lance's own `_score` column, so a
/// row type declares `_score: f64`. Table, column, query text and limit are
/// all bound parameters. Index management and other backends are out of scope.
pub struct LanceFts {
  table: &'static str,
  column: &'static str,
  query: String,
  k: i64,
  projection: Vec<&'static str>,
}

impl LanceFts {
  /// Build a search returning at most `k` hits.
  ///
  /// # Errors
  /// Rejects nonpositive `k` or a projected column from another table.
  pub fn new(
    column: &Column<Text>,
    query: impl Into<String>,
    k: i64,
    projection: &[&dyn ColumnRef],
  ) -> Result<Self, DbCoreError> {
    let invalid = |reason: String| DbCoreError::InvalidParameter {
      kind: "full-text",
      reason,
    };
    if k <= 0 {
      return Err(invalid("k must be positive".into()));
    }
    let mut names = Vec::with_capacity(projection.len());
    for projected in projection {
      if projected.table() != column.table {
        return Err(invalid(format!(
          "projected column {} belongs to {}, not {}",
          projected.name(),
          projected.table(),
          column.table
        )));
      }
      names.push(projected.name());
    }
    Ok(Self {
      table: column.table,
      column: column.name,
      query: query.into(),
      k,
      projection: names,
    })
  }

  /// Render the statement and its four bound parameters.
  #[must_use]
  pub fn to_sql(&self) -> (String, Vec<Value>) {
    let mut select: Vec<String> = self
      .projection
      .iter()
      .map(|name| quote_ident(name))
      .collect();
    select.push("_score".into());
    let sql = format!(
      "SELECT {} FROM lance_fts(?1, ?2, ?3, k = ?4) ORDER BY _score DESC",
      select.join(", ")
    );
    let params = vec![
      Value::Text(self.table.into()),
      Value::Text(self.column.into()),
      Value::Text(self.query.clone()),
      Value::Integer(self.k),
    ];
    (sql, params)
  }

  /// Run the search on a Lance session and map each hit.
  ///
  /// # Errors
  /// Propagates the connection's query error, including Lance's error naming a
  /// missing or non-text column, and row-mapping errors.
  pub async fn fetch_on<T: FromRow + Send + 'static>(
    &self,
    conn: &impl DbConnection,
  ) -> Result<Vec<T>, DbError> {
    let (sql, params) = self.to_sql();
    conn.query_map(&sql, params).await
  }
}
