# Portable L2 top-k contract

`toolu_orm::core::vector::L2TopK<N>` is a backend-neutral request for at most
`k` nearest rows. It owns a finite, dimension-checked `Vector<N>`, the vector
column, and typed projected column names in caller order. It fixes Euclidean
(L2) distance and ascending nearest-first results; equal-distance order is
unspecified. `L2Hit<T>` pairs a projected row with a finite, nonnegative `f64`
distance. Zero distance is valid.

```rust
use toolu_orm::core::{
    column::{Text, Vector as VectorColumn},
    error::DbCoreError,
    query_column::Column,
    vector::L2TopK,
};

fn nearest_request() -> Result<L2TopK<3>, DbCoreError> {
    let embedding = Column::<VectorColumn>::new("items", "embedding");
    let id = Column::<Text>::new("items", "id");
    L2TopK::new(embedding, &[1.0, 2.0, 3.0], 5, &[&id])
}
```

Construction rejects zero dimensions, wrong-length or nonfinite query vectors,
nonpositive `k`, and projected columns from a different table before SQL
rendering. An empty projection is allowed for distance-only results. The
column handle does not encode the database declaration's dimension, so a
database column with a different dimension remains an execution error.
`L2Hit::new` rejects negative and nonfinite decoded distances as row-mapping
errors.

PostgreSQL renders this request with
`SelectBuilder::from_l2_top_k(&request, conn.dialect())`. It selects the
requested fields plus a `f64` `distance` field, orders by pgvector's `<->`
distance ascending, and binds `k` as `LIMIT`. The query vector is rendered as
a checked pgvector literal. To run this example, enable the `postgres` feature
on `toolu-orm`, install the `vector` extension in the database, and use a
table declared as `items (id text PRIMARY KEY, embedding vector(3) NOT NULL)`.
The `nearest_request` function above supplies the request.

```rust
use toolu_orm::{
    connection::DbConnection,
    core::vector::L2Hit,
    query::select::SelectBuilder,
    FromRow,
};

#[derive(FromRow)]
struct NearestItem {
    id: String,
    distance: f64,
}

async fn nearest_items(
    conn: &impl DbConnection,
) -> Result<Vec<L2Hit<String>>, Box<dyn std::error::Error>> {
    let request = nearest_request()?;
    let rows: Vec<NearestItem> = SelectBuilder::from_l2_top_k(&request, conn.dialect())?
        .fetch_all_on(conn)
        .await?;
    Ok(rows
        .into_iter()
        .map(|row| L2Hit::new(row.id, row.distance))
        .collect::<Result<_, _>>()?)
}
```

For SQLite through `toolu-orm`, enable its `rusqlite` feature, add
`toolu-orm-sqlite-vec-register` as a direct dependency, and call `register()`
before opening the connection. Direct `toolu-orm-query` users can enable its
`sqlite-vec` feature; registration is still required.
Create a `vec0` table with `id TEXT PRIMARY KEY`
and `embedding FLOAT[3]`. The same `nearest_items` function uses the connection's
SQLite dialect: `from_l2_top_k` delegates to the existing `knn_for` builder,
which binds the query vector to `MATCH` and `k` to vec0's hidden scan parameter.
It projects vec0's synthesized `distance` and orders it ascending. A persisted
vec0 table queried without registration reports `no such module: vec0` through
`DbError::Query`.

The live tests return exact distances on tables without ANN indexes. The
contract leaves ANN and filtered rankings to each backend, and numeric distances
may vary with backend precision. Cosine and inner product are outside this L2
contract.

`SelectBuilder::from_l2_top_k` returns `DbCoreError::InvalidParameter` if the projection
includes the reserved `distance` name. Lance returns
`DbCoreError::PgVectorUnsupportedDialect` from this constructor: Lance search is
`lance_l2_top_k_sql`, not `from_l2_top_k`. The
backend-specific APIs are documented in [pgvector KNN](pgvector-knn.md) and
[sqlite-vec KNN](vec0-knn.md).

`toolu_orm_query::select::lance_l2_top_k_sql` renders the same request as one
exact `lance_vector_search`. The dataset string is the vector column's table,
either a namespace name such as `data.main.items` or a path the extension
accepts. The query vector is `VectorValue::array_text` cast to `FLOAT[N]`,
`k` is the checked limit, and `use_index = false` selects the exact path. The
statement projects the requested columns and `_distance` as `distance`, ordered
ascending, and binds no parameters. A projected name of `distance` or
`_distance` is refused before execution. For table `data.main.items`, column
`embedding`, query `[0.0, 0.0]`, `k = 2`, and projected `id`:

```sql
SELECT "id", "_distance" AS "distance"
FROM lance_vector_search('data.main.items', 'embedding', [0,0]::FLOAT[2], k = 2, use_index = false)
ORDER BY "_distance" ASC
```

`[0,0]` is the array text of those elements. The statement creates no ANN
index and has no `filter` argument. Filtered top-k stays a separate issue.
Existing `PgVectorOps` and `SelectBuilder::knn` remain available.

## Tests

| Lane | Binary | Test |
|---|---|---|
| default | portable_l2_contract_test | checked_request_keeps_vector_limit_and_projection |
| default | portable_l2_contract_test | invalid_request_is_refused_before_rendering |
| default | portable_l2_contract_test | hit_keeps_row_and_rejects_invalid_distance |
| default | portable_l2_sql_test | postgres_l2_request_renders_projection_distance_order_and_bound_limit |
| default | portable_l2_sql_test | postgres_l2_request_refuses_unsupported_or_ambiguous_projection |
| default | portable_l2_sql_test | sqlite_l2_request_renders_match_k_projection_and_distance_order |
| postgres | pgvector_postgres_test | portable_l2_top_k_reads_unindexed_nearest_hits_through_shared_connection |
| rusqlite-only | vec0_sqlite_vec_live_test | portable_top_k_returns_nearest_ids_and_decoded_distances |
| rusqlite-only | vec0_missing_extension_test | portable_top_k_reports_missing_sqlite_vec |
| default | lance_l2_sql_test | exact_search_renders_array_text_limit_and_distance |
| default | lance_l2_sql_test | negative_query_vector_is_inlined_as_array_text |
| default | lance_l2_sql_test | malformed_lists_are_refused_and_signed_numbers_are_kept |
| default | lance_l2_sql_test | quoted_dataset_is_escaped_and_distance_projection_is_refused |
| lancedb-smoke | lance_l2_search_test | unindexed_top_k_returns_nearest_ids_and_distances |
