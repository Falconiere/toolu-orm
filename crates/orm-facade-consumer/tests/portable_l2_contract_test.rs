//! Portable L2 request and hit contracts through the facade alone.

use toolu_orm::core::{
  column::{Text, Vector as VectorColumn},
  error::DbCoreError,
  query_column::Column,
  vector::{L2Hit, L2TopK},
};

#[test]
fn checked_request_keeps_vector_limit_and_projection() -> Result<(), DbCoreError> {
  let embedding = Column::<VectorColumn>::new("items", "embedding");
  let id = Column::<Text>::new("items", "id");
  let title = Column::<Text>::new("items", "title");
  let request = L2TopK::<3>::new(embedding, &[1.0, 2.0, 3.0], 2, &[&id, &title])?;

  assert_eq!(request.column().table, "items");
  assert_eq!(request.column().name, "embedding");
  assert_eq!(request.query().as_slice(), [1.0, 2.0, 3.0]);
  assert_eq!(request.k(), 2);
  assert_eq!(request.projection(), &["id", "title"]);
  Ok(())
}

#[test]
fn invalid_request_is_refused_before_rendering() {
  let embedding = || Column::<VectorColumn>::new("items", "embedding");
  let id = Column::<Text>::new("items", "id");
  let other_id = Column::<Text>::new("other", "id");

  assert!(matches!(
    L2TopK::<3>::new(embedding(), &[1.0, 2.0], 2, &[&id]),
    Err(DbCoreError::VectorDimension {
      expected: 3,
      actual: 2
    })
  ));
  for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
    assert!(matches!(
      L2TopK::<3>::new(embedding(), &[1.0, bad, 3.0], 2, &[&id]),
      Err(DbCoreError::InvalidParameter { kind: "vector", .. })
    ));
  }
  assert!(matches!(
    L2TopK::<0>::new(embedding(), &[], 2, &[&id]),
    Err(DbCoreError::InvalidParameter { kind: "vector", .. })
  ));
  for k in [0, -1] {
    assert!(matches!(
      L2TopK::<3>::new(embedding(), &[1.0, 2.0, 3.0], k, &[&id]),
      Err(DbCoreError::InvalidParameter { kind: "top-k", .. })
    ));
  }
  assert!(matches!(
    L2TopK::<3>::new(embedding(), &[1.0, 2.0, 3.0], 2, &[&other_id]),
    Err(DbCoreError::InvalidParameter { kind: "top-k", .. })
  ));
  assert!(L2TopK::<3>::new(embedding(), &[1.0, 2.0, 3.0], 2, &[]).is_ok());
}

#[test]
fn hit_keeps_row_and_rejects_invalid_distance() -> Result<(), DbCoreError> {
  let hit = L2Hit::new("item-1".to_owned(), 1.25)?;
  assert_eq!(hit.row(), "item-1");
  assert_eq!(hit.distance(), 1.25);
  assert_eq!(hit.into_row(), "item-1");
  assert_eq!(L2Hit::new((), 0.0)?.distance(), 0.0);

  for bad in [-0.1, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
    assert!(matches!(
      L2Hit::new((), bad),
      Err(DbCoreError::RowMapping(_))
    ));
  }
  Ok(())
}
