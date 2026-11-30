# Lance schema CREATE TABLE

`LanceNamespace::create_schema::<T>()` creates one ordinary table from a
`T: TableSchema` declaration in the attached Lance directory. It returns an
error for an existing table and never replaces its rows. The facade's
`#[table]` macro supplies `TableSchema` for scalar declarations. A hand-written
implementation can supply a fixed-size vector column; the ordinary `#[table]`
macro does not currently expose a dimension attribute.

| `ColumnType` | Lance SQL |
|---|---|
| `Text`, `Varchar`, `Char` | `VARCHAR` |
| `Integer`, `BigInt`, `SmallInt` | `BIGINT` |
| `Real` | `DOUBLE` |
| `Blob` | `BLOB` |
| `Boolean` | `BOOLEAN` |
| `Vector { element: Float, dim: N }`, `N > 0` | `FLOAT[N]` |

Columns are nullable by default. Declared defaults are refused before CREATE:
the pinned extension accepts `DEFAULT` syntax but an insert omitting that
column stored `NULL` in the real test. Callers must provide values explicitly.
`PRIMARY KEY`, `UNIQUE`, `NOT NULL`, foreign keys, checks,
auto-increment, and unique indexes return an unsupported-capability error before
CREATE. Other indexes, virtual tables, STRICT declarations, and deferred types
also fail before CREATE. ALTER and migration history remain separate operations.

The real Lance test creates scalar and vector tables in a temporary directory,
inserts rows, reopens the directory, and queries a scalar row with a shared
SELECT builder. It also checks that rejected constraints create no table and
that creating an existing table preserves its row.

## Tests

| Lane | Binary | Test |
|---|---|---|
| default | lance_create_table_test | lance_create_table_maps_portable_columns |
| lancedb-smoke | facade_only_lance_schema_test | facade_schema_creates_and_reopens_real_lance_tables |
