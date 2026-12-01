//! Per-column checks shared by Lance table creation and column addition.

use toolu_orm_core::{
  column::{ColumnDef, ColumnType, VectorElement},
  dialect::Dialect,
};

use super::sql::quoted_identifier;
use crate::{Capability, DbError, require_capabilities};

/// Refuse a column declaration the pinned Lance extension cannot honor.
///
/// Constraint guarantees map to [`DbError::UnsupportedCapability`]; defaults,
/// invalid identifiers, and unsupported types map to [`DbError::Query`].
pub(super) fn check_lance_column(column: &ColumnDef) -> Result<(), DbError> {
  quoted_identifier(&column.name).map_err(|error| DbError::Query(error.to_string()))?;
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
    | ColumnType::Boolean => Ok(()),
    ColumnType::Vector {
      element: VectorElement::Float,
      dim,
    } if *dim > 0 => Ok(()),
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
    | _) => Err(DbError::Query(format!(
      "unsupported Lance column type or default for {}: {unsupported:?}",
      column.name
    ))),
  }
}
