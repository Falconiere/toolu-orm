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

This issue defines the request and result only. Backend SQL and execution are
separate issues: [pgvector KNN](pgvector-knn.md),
[sqlite-vec KNN](vec0-knn.md), and Lance search will consume this contract
when their portable renderers land. Existing `PgVectorOps` and
`SelectBuilder::knn` remain available. PostgreSQL uses pgvector, SQLite's
three-backend acceptance leg uses rusqlite with sqlite-vec, and Lance stores
native `FLOAT[N]` arrays. Exact versus approximate nearest-neighbor search is
a backend property. Numeric distances may differ slightly with backend
precision, and this contract does not promise identical ANN or filtered
rankings. Cosine and inner product are outside the portable contract.

## Tests

| Lane | Binary | Test |
|---|---|---|
| default | portable_l2_contract_test | checked_request_keeps_vector_limit_and_projection |
| default | portable_l2_contract_test | invalid_request_is_refused_before_rendering |
| default | portable_l2_contract_test | hit_keeps_row_and_rejects_invalid_distance |
