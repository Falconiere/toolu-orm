# LanceDB bound full-text search

`toolu_orm::query::lance_fts::LanceFts` runs Lance's `lance_fts` table
function from typed columns. It binds the table, text column, query text, and
hit limit as parameters, so quoted text such as `O'Brien` is data, never SQL.
Hits come back best first, ordered by Lance's own `_score` column.

```rust
use toolu_orm::{
  connection::{DbError, LanceDbConnection},
  core::{column::{Integer, Text}, query_column::Column},
  query::lance_fts::LanceFts,
  FromRow,
};

const ID: Column<Integer> = Column::new("docs", "id");
const BODY: Column<Text> = Column::new("docs", "body");

#[derive(FromRow)]
struct Hit {
  id: i64,
  _score: f64,
}

async fn keyword(conn: &LanceDbConnection, text: &str) -> Result<Vec<Hit>, DbError> {
  LanceFts::new(&BODY, text, 10, &[&ID])?.fetch_on(conn).await
}
```

The rendered statement is
`SELECT "id", _score FROM lance_fts(?1, ?2, ?3, k = ?4) ORDER BY _score DESC`.
The row type names `_score` because that is the column Lance returns; it
cannot collide with a user column. An empty projection selects `_score` alone.

`LanceFts::new` refuses a nonpositive `k` and a projected column from another
table before any SQL. A column that exists but is not text, or a missing
column, fails at execution with the extension's `DbError::Query`, whose message
names the column. On the pinned extension a search also works without an
index; this API does not create, maintain, or require one. Filters, index
management, and a cross-backend keyword type are separate work.

## Tests

| Lane | Binary | Test |
|---|---|---|
| default | lance_fts_sql_test | request_binds_table_column_text_and_limit |
| default | lance_fts_sql_test | invalid_limit_or_foreign_projection_is_refused_before_sql |
| lancedb-smoke | lance_fts_test | keyword_hits_return_expected_ids_by_descending_score |
| lancedb-smoke | lance_fts_test | quoted_search_text_is_bound_data |
| lancedb-smoke | lance_fts_test | non_text_column_error_names_the_column |
