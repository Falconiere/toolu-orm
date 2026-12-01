//! Typed joins through a real attached Lance namespace.

use toolu_orm_connection::{DbConnection, LanceConnection, LanceDbConnection};
use toolu_orm_core::{
  alias::TableRef,
  column::{Integer, Text},
  query_column::{Column, CommonOps},
};
use toolu_orm_macros::FromRow;
use toolu_orm_query::select::SelectBuilder;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const PARENT_ID: Column<Integer> = Column::new("join_parents", "id");
const PARENT_GROUP: Column<Integer> = Column::new("join_parents", "group_id");
const GROUP_ID: Column<Integer> = Column::new("join_groups", "id");
const GROUP_LABEL: Column<Text> = Column::new("join_groups", "label");

#[derive(Debug, PartialEq, FromRow)]
struct JoinedRow {
  parent_id: i64,
  group_id: Option<i64>,
  label: Option<String>,
}

#[tokio::test]
async fn typed_inner_and_left_joins_preserve_qualified_rows_and_on_semantics() -> TestResult {
  let extension =
    std::env::var_os("LANCE_EXTENSION_PATH").ok_or("LANCE_EXTENSION_PATH required")?;
  let directory = tempfile::tempdir()?;
  let conn = LanceDbConnection::from_namespace(
    LanceConnection::open(extension)?.attach(directory.path(), "data")?,
  );
  conn
    .execute_batch("CREATE TABLE join_parents (id BIGINT, group_id BIGINT)")
    .await?;
  conn
    .execute_batch("CREATE TABLE join_groups (id BIGINT, label VARCHAR)")
    .await?;
  conn
    .execute_batch("INSERT INTO join_groups VALUES (1, 'alpha'), (2, 'beta')")
    .await?;
  conn
    .execute_batch("INSERT INTO join_parents VALUES (10, 1), (20, 2), (30, 99)")
    .await?;

  let parents = TableRef::aliased("join_parents", "p");
  let groups = TableRef::aliased("join_groups", "g");
  let p_id = parents.column(&PARENT_ID);
  let p_group = parents.column(&PARENT_GROUP);
  let g_id = groups.column(&GROUP_ID);
  let g_label = groups.column(&GROUP_LABEL);

  let inner: Vec<JoinedRow> = SelectBuilder::from_table(&parents)
    .column_as(&p_id, "parent_id")
    .column_as(&g_id, "group_id")
    .column_as(&g_label, "label")
    .join(&groups, p_group.equals(&g_id))
    .order_by(p_id.asc())
    .fetch_all_on(&conn)
    .await?;
  assert_eq!(
    inner,
    vec![
      JoinedRow {
        parent_id: 10,
        group_id: Some(1),
        label: Some("alpha".to_owned()),
      },
      JoinedRow {
        parent_id: 20,
        group_id: Some(2),
        label: Some("beta".to_owned()),
      },
    ]
  );

  let left: Vec<JoinedRow> = SelectBuilder::from_table(&parents)
    .column_as(&p_id, "parent_id")
    .column_as(&g_id, "group_id")
    .column_as(&g_label, "label")
    .left_join(&groups, p_group.equals(&g_id).and(g_label.eq("alpha")))
    .order_by(p_id.asc())
    .fetch_all_on(&conn)
    .await?;
  assert_eq!(
    left,
    vec![
      JoinedRow {
        parent_id: 10,
        group_id: Some(1),
        label: Some("alpha".to_owned()),
      },
      JoinedRow {
        parent_id: 20,
        group_id: None,
        label: None,
      },
      JoinedRow {
        parent_id: 30,
        group_id: None,
        label: None,
      },
    ]
  );

  let where_rows: Vec<JoinedRow> = SelectBuilder::from_table(&parents)
    .column_as(&p_id, "parent_id")
    .column_as(&g_id, "group_id")
    .column_as(&g_label, "label")
    .left_join(&groups, p_group.equals(&g_id))
    .filter(g_label.eq("alpha"))
    .order_by(p_id.asc())
    .fetch_all_on(&conn)
    .await?;
  assert_eq!(
    where_rows,
    vec![JoinedRow {
      parent_id: 10,
      group_id: Some(1),
      label: Some("alpha".to_owned()),
    }]
  );
  Ok(())
}
