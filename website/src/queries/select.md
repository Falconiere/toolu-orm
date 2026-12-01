# Select

`SelectBuilder` renders a `SELECT` for SQLite, Postgres, or Lance. It executes
typed reads through any selected `DbConnection`; legacy `Executor` fetch methods
remain available when a single implemented driver is active.

```rust
use toolu_orm_core::dialect::Dialect;
use toolu_orm_core::query_column::{CommonOps, NumericOps};
use toolu_orm_query::select::SelectBuilder;

let (sql, params) = SelectBuilder::new("users")
  .columns_qualified(&[&users::id, &users::email])
  .filter(users::org_id.eq("org123"))
  .filter(users::created_at.gt(0i32))
  .join("pipelines", users::id.equals(&pipelines::user_id))
  .order_by(users::created_at.desc())
  .limit(10)
  .offset(0)
  .to_sql_for(Dialect::Sqlite);
```

```sql
SELECT "users"."id", "users"."email" FROM "users"
  INNER JOIN "pipelines" ON "users"."id" = "pipelines"."user_id"
  WHERE "users"."org_id" = ?1 AND "users"."created_at" > ?2
  ORDER BY "users"."created_at" DESC LIMIT ?3 OFFSET ?4
```

Column references are table-qualified and quoted; `limit` and `offset` are bound
as parameters, not interpolated.

An offset without a limit is supported: SQLite adds the literal `LIMIT -1`
before the bound offset; Postgres and Lance render `OFFSET` alone.

## Building

| Method | Effect |
|---|---|
| `SelectBuilder::new(table)` | Start a select on `table`. `Table::select()` does the same. |
| `SelectBuilder::from_table(TableRef::aliased(t, a))` | Start a select on `t` under the alias `a` — `FROM "t" AS "a"`. `&str` and `&TableRef` also convert. |
| `SelectBuilder::raw()` | Start with no `FROM` table — for expression-only selects. |
| `SelectBuilder::from_l2_top_k(&request, dialect)` | Render a checked L2 request on PostgreSQL or sqlite-vec, including ascending distance. PostgreSQL binds `LIMIT`; sqlite-vec binds `MATCH` and `k`. |
| `.columns_raw(&["id", "email"])` | Set the column list to these quoted, bare names. These are names, not SQL expressions. |
| `.columns_typed(&[&users::id, &users::email])` | Same, from typed column references, under bare names. |
| `.columns_qualified(&[&users::id, &u.column(&users::id)])` | Same, qualified by table or alias — what a joined query needs. |
| `.column_as(&f.column(&feedback::id), "f_id")` | Add one qualified column under an output alias. |
| `.column_expr("COUNT(*)", "n")` | Add a raw expression with an alias. |
| `.column_scalar(scalar, "n")` | Add a computed expression that may bind values. See [Filters and expressions](filters.md#scalar-expressions). |
| `.filter(expr)` | Add a predicate. Repeated calls are `AND`-ed. See [Filters](filters.md). |
| `.join(table, on)` / `.left_join(table, on)` | `INNER` / `LEFT JOIN`. `table` is a `&str` or a `TableRef`; `on` is a `JoinCondition` or an `Expr`, so `a.equals(&b).and(live.eq(1))` works. |
| `.order_by(users::created_at.desc())` | `ORDER BY`. `asc()` and `desc()` come from `Column`. |
| `.limit(n)` / `.offset(n)` | Paging, bound as parameters. |
| `.table_name()` | The table this builder targets, never its alias. |
| `.table_ref()` | The same table, alias included. |

Choose a projection before fetching or rendering a row query: `new()` and the
generated `Table::select()` start with an empty select list, not `*`.
`Table::select_for::<Row>()` supplies the row type's required columns, and
`.columns_raw(users::ALL_COLUMNS)` selects every declared column.
The `columns_*` methods replace the plain column list; aliased expressions
are appended after it in their own call order.

For a self-join, qualify columns through a `TableRef`:

```rust
use toolu_orm_core::alias::TableRef;

let author = TableRef::aliased("users", "author");
let reviewer = TableRef::aliased("users", "reviewer");
let q = SelectBuilder::from_table(&author)
  .column_as(&author.column(&users::id), "author_id")
  .column_as(&reviewer.column(&users::id), "reviewer_id")
  .join(&reviewer, author.column(&users::org_id).equals(&reviewer.column(&users::org_id)));
```

## Distinct rows and grouped reports

`.distinct()` deduplicates the full projection before pagination.
`.group_by(&column)` and `.group_by_scalar(scalar)` add grouping keys;
`.having(expr)` filters groups, with repeated calls combined by `AND`.

```rust
use toolu_orm_core::expr::Scalar;

let q = UsersTable::select()
  .columns_qualified(&[&users::org_id])
  .column_scalar(Scalar::count_star(), "n")
  .group_by(&users::org_id)
  .having(Scalar::count_star().gt(Scalar::bind(1_i64)));
```

Aggregates include `count_star`, `count`, `count_distinct`, `sum`, `min`, `max`
and `avg`. Repeat an aggregate in `HAVING` instead of its output alias for
Postgres compatibility. Grouped reads with bound `HAVING` also run through
`fetch_all_on` on an attached Lance session. See the
[grouping scenarios](https://github.com/Falconiere/toolu-orm/blob/main/docs/scenarios/distinct-and-grouping.md)
for NULL results and driver-specific aggregate types.

## Composing statements

`Cte::new(name, query)` and `.with(cte)` add a `WITH` member. A CTE can declare
`.columns(&[...])` and `.recursive()`. `.union(other)` deduplicates whole rows;
`.union_all(other)` keeps duplicates. A recursive query must terminate: `UNION`
only stops revisiting rows whose entire projection is unchanged. Both set
operations also run on an attached Lance namespace through `fetch_all_on`.

```rust
use toolu_orm_query::select::Cte;

let active = Cte::new("active_users", UsersTable::select()
  .columns_raw(&["id"])
  .filter(users::status.eq("active")));
let q = SelectBuilder::from_table(active.table_ref())
  .columns_raw(&["id"])
  .with(active);
```

Set-operation arms contribute their projections, sources, joins and predicates;
their own ordering and pagination are ignored. Apply `order_by`, `limit` and
`offset` to the outer builder, and order by an output name with
`OrderBy::alias_asc("id")` or `alias_desc`.

A select also works inside `Scalar::subquery`, `Scalar::in_subquery`,
`Scalar::not_in_subquery`, `Expr::exists` and `Expr::not_exists`. Table-valued
functions can be sources through `TableRef::function`. Nested builders keep
one parameter sequence. A scalar subquery should project one column and at most
one row: Postgres rejects multiple rows, while SQLite uses the first. See the
[composition scenarios](https://github.com/Falconiere/toolu-orm/blob/main/docs/scenarios/query-composition.md)
for recursive walks, correlated subqueries and table functions.

## Lance L2 top-k

`lance_l2_top_k_sql(&request)` renders a checked `L2TopK<N>` as one exact
`lance_vector_search`. The dataset is the vector column's table name. The
query vector is inlined as `FLOAT[N]` text, `k` is inlined, and
`use_index = false` keeps the search exact. The result alias is `distance`.
The string binds nothing, so execute it with an empty parameter list. A
projected column named `distance` or `_distance` is refused before execution.
ANN indexes and filtered top-k are not part of this statement.

## Rendering

Every builder renders to `(String, Vec<Value>)`:

| Method | Returns |
|---|---|
| `.to_sql_for(dialect)` | SQL for that dialect — `?N` for `Dialect::Sqlite` and `Dialect::Lance`, `$N` for `Dialect::Postgres`. |
| `.to_sql()` | Same, for `Dialect::CURRENT` (the dialect implied by the active features). |
| `.to_count_sql_for(dialect)` / `.to_count_sql()` | Count matching rows; distinct, grouped and compound queries count a derived table. Drops outer ordering and pagination. |
| `.to_exists_sql_for(dialect)` / `.to_exists_sql()` | Check for a matching row or group, ignoring outer ordering and pagination. |
| `.to_first_row_sql_for(dialect)` / `.to_first_row_sql()` | Render the first-row form used by `fetch_one` and `fetch_optional`; see the limit behavior below. |

Rendering never touches the database, which is why the builders compile with any
feature combination and are straightforward to unit test.
Explicit Lance rendering also works when both `postgres` and `lancedb` features
are enabled; `CURRENT` follows the compile-time feature choice. The
[session-selected dialect scenarios](https://github.com/Falconiere/toolu-orm/blob/main/docs/scenarios/session-selected-dialect.md)
cover parameter order, identifier escaping, and the pinned Lance SQL matrix.

## Executing

For PostgreSQL or rusqlite/sqlite-vec vector search, build a checked `L2TopK<N>` request, pass the
connection's dialect to `SelectBuilder::from_l2_top_k`, then call
`fetch_all_on(&conn)`. The result includes projected fields followed by a
`f64` field named `distance`; derive `FromRow` for that row shape and pass each
decoded distance through `L2Hit::new` before exposing it. A table without an
ANN index still returns exact nearest rows. A projected source column named
`distance` is refused because it would collide with the result field. SQLite
requires a registered sqlite-vec extension and a `vec0` table; without the
extension, the query reports `no such module: vec0`. Lance uses
`lance_l2_top_k_sql` instead of `from_l2_top_k`. Filtered top-k ranking is
separate follow-up work. The
[portable L2 top-k scenario](https://github.com/Falconiere/toolu-orm/blob/main/docs/scenarios/portable-l2-top-k.md)
shows the required database extension, table declaration, and Rust row type.

Use async `fetch_all_on`, `fetch_one_on`, or `fetch_optional_on` with a
`DbConnection`. The connection chooses both SQL dialect and row decoder, so one
typed query function can read through PostgreSQL, SQLite, or Lance, including
mixed-feature builds. These methods return `DbError`; an empty `fetch_one_on`
returns `DbError::NotFound { table }`, while `fetch_optional_on` returns `None`.
They preserve the first-row limit behavior described below. See the
[shared SELECT scenario](https://github.com/Falconiere/toolu-orm/blob/main/docs/scenarios/portable-reads.md).
That scenario runs the same projected, bound, ordered and paged read on real
PostgreSQL, rusqlite, libsql and Lance sessions; the SQL-looking quoted value
stays a filter value.

```rust
let all: Vec<User> = UsersTable::select_for::<User>()
  .filter(users::org_id.eq("org123"))
  .fetch_all_on(&conn)
  .await?;
```

With exactly one driver feature active, the legacy fetch methods take an
`Executor`: `libsql::Connection`, `rusqlite::Connection`,
`tokio_postgres::Client`, or the supported query transaction wrapper.
`toolu_orm_connection::RusqliteConnection` also implements `Executor` directly.
For libsql's connection wrapper, pass `conn.inner_conn()`.
See [Connections](../drivers/index.md) and [Transactions](transactions.md).

The builder asks its executor for `dialect()` and renders that dialect before
execution. Built-in libsql and rusqlite executors select SQLite; the Postgres
client and query transaction select Postgres. Lance uses `DbConnection` for
shared reads. Shared write builders separately reject Lance
conflict policies and ordinary DML `RETURNING` before execution; see
[Runtime capability checks](mutations.md#runtime-capability-checks).

```rust
let all: Vec<User> = UsersTable::select_for::<User>().fetch_all(&conn).await?;

let one: User = UsersTable::select_for::<User>()
  .filter(users::id.eq("u_1"))
  .fetch_one(&conn)          // QueryError::NotFound when there is no row
  .await?;

let maybe: Option<User> = UsersTable::select_for::<User>()
  .filter(users::id.eq("nope"))
  .fetch_optional(&conn)     // None when there is no row
  .await?;

let n: i64      = UsersTable::select().count(&conn).await?;
let any: bool   = UsersTable::select().filter(users::org_id.eq("org123")).exists(&conn).await?;
```

`fetch_all`, `fetch_one` and `fetch_optional` are generic over
[`FromRow`](../schema/row-mapping.md); `count` and `exists` are not, they render
the count/exists form of the query.

With no limit or a nonnegative limit, legacy first-row fetches and shared reads
on PostgreSQL and SQLite request **at most one row**, so only one row is decoded.
The pinned Lance extension drops filtered queries with `LIMIT 1`; shared Lance
reads request up to two rows and return the first. A decoding error in the
second Lance row can therefore fail a first-row read.
Filters, `ORDER BY` and `OFFSET` are preserved; an explicit `.limit(0)` still
yields no row, and an explicit positive limit still yields that page's first
row. Use `fetch_all` when you want the whole result set.

An explicitly negative limit is preserved: SQLite treats it as unbounded,
so these methods can decode every matching row before returning the first;
Postgres rejects it.

`select_for::<T>()` initializes the column list from `T::REQUIRED_COLUMNS`.
It returns an ordinary `SelectBuilder`, so use the same row type when fetching
and keep any later projection changes compatible with that type. You can also
set the projection explicitly with `select()` and `columns_raw`.

On the rusqlite driver these methods are synchronous — same names, no `.await`.

> Multiple driver features on `toolu-orm-query` disable the executor: the
> builders and `to_sql_for` still work, `fetch_*` is not compiled. See
> [Installation](../getting-started/installation.md).

## Lance keyword search

`toolu_orm::query::lance_fts::LanceFts` runs Lance's `lance_fts` full-text
search through a `DbConnection`. The table, text column, query text and hit
limit are bound parameters, and hits return best first by Lance's `_score`,
which the row type declares:

```rust
#[derive(FromRow)]
struct Hit { id: i64, _score: f64 }

let hits: Vec<Hit> = LanceFts::new(&docs::body, "O'Brien", 10, &[&docs::id])?
  .fetch_on(&conn)
  .await?;
```

A nonpositive limit or a projected column from another table is refused before
SQL; a non-text or missing column returns the extension's `DbError::Query`
naming it. It does not manage indexes and is Lance-only. See the
[Lance full-text scenario](https://github.com/Falconiere/toolu-orm/blob/main/docs/scenarios/lancedb-full-text-search.md).
