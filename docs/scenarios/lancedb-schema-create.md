# Lance schema CREATE TABLE

`LanceNamespace::create_schema::<T>()` creates one ordinary table from a
`T: TableSchema` declaration in the attached Lance directory. It returns an
error for an existing table and never replaces its rows. The facade's
`#[table]` macro supplies `TableSchema` for scalar declarations. A hand-written
implementation can supply a fixed-size vector column; the ordinary `#[table]`
macro does not currently expose a dimension attribute.
Call `namespace.create_schema::<T>()` before passing the namespace to
`LanceDbConnection::from_namespace`.

| `ColumnType` | Lance SQL |
|---|---|
| `Text`, `Varchar`, `Char` | `VARCHAR` |
| `Integer`, `BigInt`, `SmallInt` | `BIGINT` |
| `Real` | `DOUBLE` |
| `Blob` | `BLOB` |
| `Boolean` | `BOOLEAN` |
| `Vector { element: Float, dim: N }`, `N > 0` | `FLOAT[N]` |

Columns are nullable. Text lengths and narrower integer widths map to the SQL
types shown in the table. Identifiers must start with an ASCII letter or
underscore and contain only ASCII letters, digits, or underscores. Empty tables
and case-insensitive duplicate column names are refused.

The pinned extension accepts `DEFAULT` syntax, but a probe that omitted a
defaulted column from an insert stored `NULL`. The adapter refuses declared
defaults before CREATE.
`PRIMARY KEY`, `UNIQUE`, `NOT NULL`, foreign keys, checks,
auto-increment, and unique indexes return `DbError::UnsupportedCapability`
before CREATE. Other indexes, virtual tables, STRICT declarations, and
unsupported types such as UUID return `DbError::Query`. Lance migration
generation still emits an unsupported-migration comment (issue #181). To add,
rename, or drop columns later, see [Lance column ALTER TABLE](lancedb-schema-alter.md).

The real Lance test creates scalar and vector tables in a temporary directory,
inserts rows, reopens the directory, and queries a scalar row with a shared
SELECT builder. It verifies that rejected constraints, UUID columns, and
defaults create no table and that a duplicate CREATE preserves existing rows.
A separate test switches the active DuckDB catalog with `USE memory` and
verifies that schema creation still targets the attached Lance catalog.
Run the fixture with `bash scripts/check-lancedb-smoke.sh`.

## Tests

| Lane | Binary | Test |
|---|---|---|
| default | lance_create_table_test | lance_create_table_maps_portable_columns |
| lancedb-smoke | facade_only_lance_schema_test | facade_schema_creates_and_reopens_real_lance_tables |
| lancedb-smoke | facade_only_lance_schema_test | facade_schema_creates_in_attached_catalog_after_use_changes |
