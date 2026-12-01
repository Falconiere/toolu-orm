# Lance column ALTER TABLE

`LanceNamespace` changes the columns of an existing Lance table in three
validated forms. Every check runs before an ALTER statement executes, so a
refusal leaves the table's rows and columns unchanged.

| Method | Lance SQL | Refused before ALTER |
|---|---|---|
| `add_column::<T>(column)` | `ALTER TABLE "<catalog>".main."<table>" ADD COLUMN "<column>" <type>` | `column` not declared on `T`; absent table; a name that already exists; constraints and defaults; unsupported types |
| `rename_column(table, old, new)` | `ALTER TABLE ... RENAME COLUMN "<old>" TO "<new>"` | absent table or `old`; `new` already exists |
| `drop_column(table, column)` | `ALTER TABLE ... DROP COLUMN "<column>"` | absent table or column; the table's only column |

`add_column::<T>` takes the table name and column declaration from `T`, so a
declaration that gains a field adds exactly that column. The column is nullable
and existing rows read it as NULL. It accepts the same column types as
[schema creation](lancedb-schema-create.md). Constraints (`PRIMARY KEY`,
`UNIQUE`, `NOT NULL`, foreign keys, checks), including a table-level primary
key, foreign key, or unique index covering the column, return
`DbError::UnsupportedCapability`; another index covering it returns
`DbError::Query` because Lance indexes are created separately. Defaults, unsupported types, and invalid
identifiers return `DbError::Query`. The statement names the attached catalog,
so a later `USE memory` does not redirect it. Name lookups ignore case, as
DuckDB does.

## Type and dimension changes

The pinned extension does not convert stored columns:
`ALTER COLUMN ... TYPE` fails with a cast error for scalar and fixed-size
vector columns ([probe](lancedb-ddl-constraints-search.md)). The adapter never
attempts a cast. Asking `add_column::<T>` for a name that already exists,
including the same vector at another dimension, returns `DbError::Query`. The
message describes the replacement-column workflow:

1. add a new column with the new type,
2. copy values with `UPDATE`,
3. drop the old column,
4. rename the new column to the old name.

Lance migration generation is still unsupported (issue #181).

## Tests

Run the fixtures with `bash scripts/check-lancedb-smoke.sh`.

| Lane | Binary | Test |
|---|---|---|
| default | lance_create_table_test | lance_add_column_renders_catalog_target |
| lancedb-smoke | facade_only_lance_alter_test | facade_alter_adds_renames_and_drops_columns_on_real_lance |
| lancedb-smoke | facade_only_lance_alter_test | facade_alter_refuses_vector_dimension_change |
| lancedb-smoke | facade_only_lance_alter_test | facade_alter_targets_attached_catalog_after_use_changes |

The first Lance test adds a nullable column to a populated table and checks,
after a reopen, that the old row reads NULL in it. It then renames and drops
that column, again across reopens. It also checks that NOT NULL, duplicate-name,
rename-collision, and absent-column requests are refused. The catalog test also
refuses a column that `T` places in a table-level primary key. The second stores a
`FLOAT[3]` vector, is refused a `FLOAT[4]` request, and still reads the
original vector type and value after a reopen.
