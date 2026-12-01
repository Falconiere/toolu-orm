//! Unindexed Lance L2 search SQL: exact text, escaped datasets, refused distance names.

use toolu_orm_core::{
  column::{Integer, Vector},
  error::DbCoreError,
  query_column::Column,
  vector::L2TopK,
};
type TestResult = Result<(), Box<dyn std::error::Error>>;

fn render(request: &L2TopK<2>) -> Result<String, DbCoreError> {
  toolu_orm_query::select::lance_l2_top_k_sql(request)
}

const EXACT_SEARCH_SQL: &str = concat!(
  r#"SELECT "id", "_distance" AS "distance" FROM "#,
  r#"lance_vector_search('data.main.items', 'embedding', [0,0]::FLOAT[2], "#,
  r#"k = 2, use_index = false) ORDER BY "_distance" ASC"#
);

fn projected(table: &'static str, name: &'static str) -> Result<L2TopK<2>, DbCoreError> {
  let embedding = Column::<Vector>::new(table, "embedding");
  let column = Column::<Integer>::new(table, name);
  L2TopK::<2>::new(embedding, &[0.0_f32, 0.0_f32], 2, &[&column])
}

fn refuse_distance_name(name: &'static str) -> TestResult {
  let request = projected("data.main.items", name)?;
  match render(&request) {
    Err(DbCoreError::InvalidParameter { kind: "top-k", .. }) => Ok(()),
    Err(error) => Err(error.into()),
    Ok(sql) => Err(format!("projected {name} rendered SQL: {sql}").into()),
  }
}

#[test]
fn exact_search_renders_array_text_limit_and_distance() -> TestResult {
  let embedding = Column::<Vector>::new("data.main.items", "embedding");
  let id = Column::<Integer>::new("data.main.items", "id");
  let request = L2TopK::<2>::new(embedding, &[0.0_f32, 0.0_f32], 2, &[&id])?;
  let sql = render(&request)?;
  assert_eq!(sql, EXACT_SEARCH_SQL);
  assert!(sql.contains("use_index = false"));
  assert!(!sql.contains("filter"));
  assert!(!sql.contains("CREATE INDEX"));
  Ok(())
}

#[test]
fn negative_query_vector_is_inlined_as_array_text() -> TestResult {
  let embedding = Column::<Vector>::new("data.main.items", "embedding");
  let id = Column::<Integer>::new("data.main.items", "id");
  let request = L2TopK::<2>::new(embedding, &[-1.5_f32, 2.5_f32], 2, &[&id])?;
  let sql = render(&request)?;
  assert_eq!(
    sql,
    concat!(
      r#"SELECT "id", "_distance" AS "distance" FROM "#,
      r#"lance_vector_search('data.main.items', 'embedding', [-1.5,2.5]::FLOAT[2], "#,
      r#"k = 2, use_index = false) ORDER BY "_distance" ASC"#
    )
  );
  Ok(())
}

#[test]
fn malformed_lists_are_refused_and_signed_numbers_are_kept() {
  for literal in ["[1,,2]", "[,1]", "[1,]", "[]", "[1';drop]"] {
    assert!(
      !toolu_orm_query::select::is_numeric_list(literal),
      "{literal}"
    );
  }
  for literal in ["[-1.5,2.5]", "[-0,1]", "[1.5e-10]", "[0,0]"] {
    assert!(
      toolu_orm_query::select::is_numeric_list(literal),
      "{literal}"
    );
  }
}

#[test]
fn quoted_dataset_is_escaped_and_distance_projection_is_refused() -> TestResult {
  let sql = render(&projected("a'b", "id")?)?;
  assert!(sql.contains("'a''b'"));
  refuse_distance_name("distance")?;
  refuse_distance_name("_distance")?;
  refuse_distance_name("Distance")?;
  Ok(())
}
