//! One checked L2 top-k request for backend-specific renderers.

use super::Vector;
use crate::{
  column,
  error::DbCoreError,
  query_column::{Column, ColumnRef},
};

/// A dimension-checked L2 search request with ascending distance order.
///
/// Backends may use exact search or ANN; equal-distance order is unspecified.
/// Rendering and filtered ranking belong to backend-specific query code.
pub struct L2TopK<const N: usize> {
  column: Column<column::Vector>,
  query: Vector<N>,
  k: i64,
  projection: Vec<&'static str>,
}

impl<const N: usize> L2TopK<N> {
  /// Build a request without selecting a database dialect.
  ///
  /// An empty projection requests distance alone. Projected columns must come
  /// from the vector column's table; the database validates its declared
  /// dimension when a renderer executes the request.
  ///
  /// # Errors
  /// Rejects a zero, wrong-length or nonfinite query vector, nonpositive `k`,
  /// or a projected column from another table.
  pub fn new(
    column: Column<column::Vector>,
    query: &[f32],
    k: i64,
    projection: &[&dyn ColumnRef],
  ) -> Result<Self, DbCoreError> {
    let query = Vector::<N>::new(query)?;
    if k <= 0 {
      return Err(DbCoreError::InvalidParameter {
        kind: "top-k",
        reason: "k must be positive".into(),
      });
    }
    let mut names = Vec::with_capacity(projection.len());
    for projected in projection {
      if projected.table() != column.table {
        return Err(DbCoreError::InvalidParameter {
          kind: "top-k",
          reason: format!(
            "projected column {} belongs to {}, not {}",
            projected.name(),
            projected.table(),
            column.table
          ),
        });
      }
      names.push(projected.name());
    }
    Ok(Self {
      column,
      query,
      k,
      projection: names,
    })
  }

  /// The vector column to search.
  #[must_use]
  pub fn column(&self) -> &Column<column::Vector> {
    &self.column
  }

  /// The validated search vector.
  #[must_use]
  pub fn query(&self) -> &Vector<N> {
    &self.query
  }

  /// The positive maximum number of hits.
  #[must_use]
  pub fn k(&self) -> i64 {
    self.k
  }

  /// Projected column names, in caller order.
  #[must_use]
  pub fn projection(&self) -> &[&'static str] {
    &self.projection
  }
}
