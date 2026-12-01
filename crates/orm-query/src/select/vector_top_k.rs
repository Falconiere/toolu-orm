//! PostgreSQL and SQLite rendering for the shared L2 top-k request.

use toolu_orm_core::{
  dialect::Dialect, error::DbCoreError, expr::OrderBy, pgvector::PgVectorOps, value::Value, vec0,
  vector::L2TopK,
};

use super::SelectBuilder;

impl SelectBuilder {
  /// Render a checked L2 request for the selected backend.
  ///
  /// Projects the requested columns and an `f64` `distance`, then orders
  /// nearest first. Decode both with `FromRow` and validate distances with
  /// `L2Hit::new` after `fetch_all_on`.
  ///
  /// # Errors
  /// Refuses backends without a renderer and a projected column named
  /// `distance`, which would make the result ambiguous.
  pub fn from_l2_top_k<const N: usize>(
    request: &L2TopK<N>,
    dialect: Dialect,
  ) -> Result<Self, DbCoreError> {
    if request.projection().contains(&"distance") {
      return Err(DbCoreError::InvalidParameter {
        kind: "top-k",
        reason: "projected column distance conflicts with the result distance".into(),
      });
    }
    if dialect == Dialect::Sqlite {
      let distance = vec0::distance_for(dialect)?;
      return Ok(
        Self::new(request.column().table)
          .columns_raw(request.projection())
          .column_expr(distance.sql(), "distance")
          .knn_for(
            dialect,
            request.column(),
            Value::vector(request.query().as_slice()),
            request.k(),
          )?
          .order_by(distance),
      );
    }
    let distance = request
      .column()
      .l2_distance_for(dialect, request.query().as_slice())?;
    Ok(
      Self::new(request.column().table)
        .columns_raw(request.projection())
        .column_expr(distance.sql(), "distance")
        .order_by(OrderBy::alias_asc("distance"))
        .limit(request.k()),
    )
  }
}
