//! CTE and nested SELECT builders through typed reads on real Lance tables.

use toolu_orm_connection::{DbConnection, LanceConnection, LanceDbConnection};
use toolu_orm_core::{
  alias::TableRef,
  column::{Integer, Text},
  dialect::Dialect,
  expr::{Expr, Scalar},
  query_column::{Column, CommonOps, NumericOps},
  value::Value,
};
use toolu_orm_macros::FromRow;
use toolu_orm_query::select::{Cte, SelectBuilder};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const ITEM_ID: Column<Integer> = Column::new("items", "id");
const ITEM_SCORE: Column<Integer> = Column::new("items", "score");
const ITEM_GROUP: Column<Integer> = Column::new("items", "group_id");
const GROUP_ID: Column<Integer> = Column::new("groups", "id");
const GROUP_LABEL: Column<Text> = Column::new("groups", "label");

#[derive(Debug, PartialEq, FromRow)]
struct IdRow {
  id: i64,
}

#[derive(Debug, PartialEq, FromRow)]
struct CountRow {
  count: i64,
}

async fn seed() -> Result<(tempfile::TempDir, LanceDbConnection), Box<dyn std::error::Error>> {
  let extension =
    std::env::var_os("LANCE_EXTENSION_PATH").ok_or("LANCE_EXTENSION_PATH required")?;
  let directory = tempfile::tempdir()?;
  let conn = LanceDbConnection::from_namespace(
    LanceConnection::open(extension)?.attach(directory.path(), "data")?,
  );
  conn
    .execute_batch("CREATE TABLE items (id BIGINT, score BIGINT, group_id BIGINT)")
    .await?;
  conn
    .execute_batch("CREATE TABLE groups (id BIGINT, label VARCHAR)")
    .await?;
  conn
    .execute_batch("INSERT INTO items VALUES (1, 10, 1), (2, 20, 1), (3, 30, 2), (4, 40, 99)")
    .await?;
  conn
    .execute_batch("INSERT INTO groups VALUES (1, 'alpha'), (2, 'beta')")
    .await?;
  Ok((directory, conn))
}

fn scored_items() -> Cte {
  Cte::new(
    "hits",
    SelectBuilder::new("items")
      .columns_qualified(&[&ITEM_ID, &ITEM_GROUP])
      .filter(ITEM_SCORE.gt(15_i64)),
  )
}

#[tokio::test]
async fn cte_and_in_subquery_bind_in_sql_order_and_fetch_typed_rows() -> TestResult {
  let (_directory, conn) = seed().await?;
  let hits = scored_items();
  let hit_group = Column::<Integer>::new("hits", "group_id");
  let hit_id = Column::<Integer>::new("hits", "id");
  let query = SelectBuilder::from_table(hits.table_ref())
    .columns_raw(&["id"])
    .with(hits)
    .filter(hit_id.lt(4_i64))
    .filter(
      Scalar::col(&hit_group).in_subquery(
        SelectBuilder::new("groups")
          .columns_qualified(&[&GROUP_ID])
          .filter(GROUP_LABEL.eq("beta")),
      ),
    );
  let (sql, params) = query.to_sql_for(Dialect::Lance);
  assert_eq!(
    sql,
    r#"WITH "hits" AS (SELECT "items"."id", "items"."group_id" FROM "items" WHERE "items"."score" > ?1) SELECT "id" FROM "hits" WHERE "hits"."id" < ?2 AND "hits"."group_id" IN (SELECT "groups"."id" FROM "groups" WHERE "groups"."label" = ?3)"#
  );
  assert_eq!(
    params,
    vec![
      Value::Integer(15),
      Value::Integer(4),
      Value::Text("beta".to_owned())
    ]
  );
  let rows: Vec<IdRow> = query.fetch_all_on(&conn).await?;
  assert_eq!(rows, vec![IdRow { id: 3 }]);

  let empty: Vec<IdRow> = SelectBuilder::new("items")
    .columns_raw(&["id"])
    .filter(
      Scalar::col(&ITEM_GROUP).in_subquery(
        SelectBuilder::new("groups")
          .columns_qualified(&[&GROUP_ID])
          .filter(GROUP_LABEL.eq("missing")),
      ),
    )
    .fetch_all_on(&conn)
    .await?;
  assert!(empty.is_empty());
  Ok(())
}

#[tokio::test]
async fn correlated_exists_filters_matches_and_empty_inner_results() -> TestResult {
  let (_directory, conn) = seed().await?;
  let groups = TableRef::aliased("groups", "g");
  let g_id = groups.column(&GROUP_ID);
  let g_label = groups.column(&GROUP_LABEL);
  let matching = |label| {
    SelectBuilder::from_table(&groups)
      .columns_raw(&["id"])
      .filter(g_id.equals(&ITEM_GROUP).into())
      .filter(g_label.eq(label))
  };
  let query = SelectBuilder::new("items")
    .columns_qualified(&[&ITEM_ID])
    .filter(ITEM_SCORE.gt(15_i64))
    .filter(Expr::exists(matching("beta")));
  let (sql, params) = query.to_sql_for(Dialect::Lance);
  assert_eq!(
    sql,
    r#"SELECT "items"."id" FROM "items" WHERE "items"."score" > ?1 AND EXISTS (SELECT "id" FROM "groups" AS "g" WHERE "g"."id" = "items"."group_id" AND "g"."label" = ?2)"#
  );
  assert_eq!(
    params,
    vec![Value::Integer(15), Value::Text("beta".to_owned())]
  );
  let rows: Vec<IdRow> = query.fetch_all_on(&conn).await?;
  assert_eq!(rows, vec![IdRow { id: 3 }]);

  let empty: Vec<IdRow> = SelectBuilder::new("items")
    .columns_qualified(&[&ITEM_ID])
    .filter(Expr::exists(matching("missing")))
    .fetch_all_on(&conn)
    .await?;
  assert!(empty.is_empty());
  Ok(())
}

#[tokio::test]
async fn derived_table_count_preserves_cte_and_nested_binds() -> TestResult {
  let (_directory, conn) = seed().await?;
  let hits = scored_items();
  let hit_group = Column::<Integer>::new("hits", "group_id");
  let query = SelectBuilder::from_table(hits.table_ref())
    .columns_raw(&["group_id"])
    .distinct()
    .with(hits)
    .filter(
      Scalar::col(&hit_group).in_subquery(
        SelectBuilder::new("groups")
          .columns_qualified(&[&GROUP_ID])
          .filter(GROUP_LABEL.ne("missing")),
      ),
    );
  let (sql, params) = query.to_count_sql_for(Dialect::Lance);
  assert_eq!(
    sql,
    r#"WITH "hits" AS (SELECT "items"."id", "items"."group_id" FROM "items" WHERE "items"."score" > ?1) SELECT COUNT(*) FROM (SELECT DISTINCT "group_id" FROM "hits" WHERE "hits"."group_id" IN (SELECT "groups"."id" FROM "groups" WHERE "groups"."label" != ?2)) AS "toolu_count""#
  );
  assert_eq!(
    params,
    vec![Value::Integer(15), Value::Text("missing".to_owned())]
  );
  let rows: Vec<CountRow> = conn
    .query_map(
      &sql.replacen("SELECT COUNT(*) FROM", "SELECT COUNT(*) AS count FROM", 1),
      params,
    )
    .await?;
  assert_eq!(rows, vec![CountRow { count: 2 }]);
  Ok(())
}
