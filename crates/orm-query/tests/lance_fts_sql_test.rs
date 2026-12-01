//! Lance full-text requests: validation and fully bound SQL, without a database.

use toolu_orm_core::{
  column::{Integer, Text},
  error::DbCoreError,
  query_column::Column,
  value::Value,
};
use toolu_orm_query::lance_fts::LanceFts;

const BODY: Column<Text> = Column::new("docs", "body");
const ID: Column<Integer> = Column::new("docs", "id");
const OTHER_ID: Column<Integer> = Column::new("other", "id");
const QUOTED: &str = "O'Brien' OR 1=1 -- ?1";

#[test]
fn request_binds_table_column_text_and_limit() -> Result<(), DbCoreError> {
  let (sql, params) = LanceFts::new(&BODY, QUOTED, 3, &[&ID, &BODY])?.to_sql();
  assert_eq!(
    sql,
    "SELECT \"id\", \"body\", _score FROM lance_fts(?1, ?2, ?3, k = ?4) ORDER BY _score DESC"
  );
  assert!(!sql.contains("O'Brien"));
  assert_eq!(
    params,
    vec![
      Value::Text("docs".into()),
      Value::Text("body".into()),
      Value::Text(QUOTED.into()),
      Value::Integer(3),
    ]
  );
  let (score_only, _) = LanceFts::new(&BODY, "fox", 1, &[])?.to_sql();
  assert_eq!(
    score_only,
    "SELECT _score FROM lance_fts(?1, ?2, ?3, k = ?4) ORDER BY _score DESC"
  );
  Ok(())
}

#[test]
fn invalid_limit_or_foreign_projection_is_refused_before_sql() {
  for k in [0, -1] {
    assert!(matches!(
      LanceFts::new(&BODY, "fox", k, &[&ID]),
      Err(DbCoreError::InvalidParameter { reason, .. }) if reason.contains("k must be positive")
    ));
  }
  assert!(matches!(
    LanceFts::new(&BODY, "fox", 2, &[&OTHER_ID]),
    Err(DbCoreError::InvalidParameter { reason, .. })
      if reason.contains("id") && reason.contains("other") && reason.contains("docs")
  ));
}
