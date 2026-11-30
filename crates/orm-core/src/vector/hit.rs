//! A projected row paired with its validated L2 distance.

use crate::error::DbCoreError;

/// A projected row and its finite, nonnegative Euclidean distance.
///
/// Renderers return hits in ascending distance order; ties are unspecified.
pub struct L2Hit<T> {
  row: T,
  distance: f64,
}

impl<T> L2Hit<T> {
  /// Validate a decoded distance before exposing the hit.
  ///
  /// # Errors
  /// Returns a row-mapping error for negative or nonfinite distances.
  pub fn new(row: T, distance: f64) -> Result<Self, DbCoreError> {
    if !distance.is_finite() || distance < 0.0 {
      return Err(DbCoreError::RowMapping(format!(
        "invalid L2 distance: {distance}"
      )));
    }
    Ok(Self { row, distance })
  }

  /// The projected row.
  #[must_use]
  pub fn row(&self) -> &T {
    &self.row
  }

  /// The Euclidean distance from the query vector.
  #[must_use]
  pub fn distance(&self) -> f64 {
    self.distance
  }

  /// Consume the hit and return its projected row.
  #[must_use]
  pub fn into_row(self) -> T {
    self.row
  }
}
