use toolu_orm_core::{
  column::{Text, Vector},
  dialect::Dialect,
  error::DbCoreError,
  query_column::Column,
  value::Value,
  vector::L2TopK,
};
use toolu_orm_query::select::SelectBuilder;

const EMBEDDING: Column<Vector> = Column::new("items", "embedding");
const ID: Column<Text> = Column::new("items", "id");
const LABEL: Column<Text> = Column::new("items", "label");
const DISTANCE: Column<Text> = Column::new("items", "distance");

#[test]
fn postgres_l2_request_renders_projection_distance_order_and_bound_limit() -> Result<(), DbCoreError>
{
  let request = L2TopK::<3>::new(EMBEDDING, &[0.0, 0.0, 0.0], 2, &[&ID, &LABEL])?;
  let (sql, params) =
    SelectBuilder::from_l2_top_k(&request, Dialect::Postgres)?.to_sql_for(Dialect::Postgres);
  assert!(sql.starts_with("SELECT \"id\", \"label\", \"items\".\"embedding\" <->"));
  assert!(!sql.contains("::float8"));
  assert!(sql.contains("AS \"distance\" FROM \"items\" ORDER BY \"distance\" ASC LIMIT $1"));
  assert_eq!(params, vec![Value::Integer(2)]);
  Ok(())
}

#[test]
fn sqlite_l2_request_renders_match_k_projection_and_distance_order() -> Result<(), DbCoreError> {
  let request = L2TopK::<3>::new(EMBEDDING, &[0.0, 1.0, 2.0], 2, &[&ID, &LABEL])?;
  let (sql, params) =
    SelectBuilder::from_l2_top_k(&request, Dialect::Sqlite)?.to_sql_for(Dialect::Sqlite);
  assert_eq!(
    sql,
    concat!(
      "SELECT \"id\", \"label\", \"distance\" AS \"distance\" FROM \"items\"",
      " WHERE \"items\".\"embedding\" MATCH ?1 AND \"k\" = ?2",
      " ORDER BY \"distance\" ASC"
    )
  );
  assert_eq!(
    params,
    vec![Value::vector(&[0.0, 1.0, 2.0]), Value::Integer(2)]
  );
  Ok(())
}

#[test]
fn postgres_l2_request_refuses_unsupported_or_ambiguous_projection() -> Result<(), DbCoreError> {
  let request = L2TopK::<3>::new(EMBEDDING, &[0.0, 0.0, 0.0], 2, &[&ID])?;
  assert!(matches!(
    SelectBuilder::from_l2_top_k(&request, Dialect::Lance),
    Err(DbCoreError::PgVectorUnsupportedDialect { .. })
  ));
  let ambiguous = L2TopK::<3>::new(EMBEDDING, &[0.0, 0.0, 0.0], 2, &[&DISTANCE])?;
  assert!(matches!(
    SelectBuilder::from_l2_top_k(&ambiguous, Dialect::Postgres),
    Err(DbCoreError::InvalidParameter { .. })
  ));
  Ok(())
}
