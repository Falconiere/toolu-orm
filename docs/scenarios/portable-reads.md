# Shared SELECT execution

`SelectBuilder` has async `fetch_all_on`, `fetch_one_on`, and
`fetch_optional_on` for any `DbConnection`. Each call renders for the session's
`dialect()` and passes bound values to its `query_map`, which chooses the row
decoder. The same typed read function runs without a dialect branch on live
PostgreSQL, rusqlite with sqlite-vec, libsql, and an attached Lance namespace.
The Lance test also runs with `postgres,rusqlite,lancedb` features enabled to
prove that mixed-feature compilation does not select the wrong row decoder.

The real-data test inserts IDs and a SQL-looking Unicode label, then reads
exactly the matching derived rows through a bound filter. One shared query
projects typed columns, orders by ID, and returns the same two-row page after
`LIMIT 2 OFFSET 1` on real PostgreSQL, rusqlite, libsql, and Lance sessions.
An unmatched filter
returns an empty vector or `None`, while `fetch_one_on` returns
`DbError::NotFound { table }`. A missing table propagates `DbError::Query`.
First-row calls preserve `LIMIT 0` as empty and negative limits as the selected
backend defines them. The pinned Lance extension drops filtered `LIMIT 1` rows,
so portable first-row execution asks Lance for at most two rows and returns the
first. Other drivers ask for one row. Legacy
`fetch_all`, `fetch_one`, and `fetch_optional` remain on their single-driver
`Executor` API and return `QueryError`.

## Tests

| Lane | Binary | Test |
| --- | --- | --- |
| postgres | portable_read_test | postgres_bound_reads_and_empty_rows |
| rusqlite-only | portable_read_test | rusqlite_bound_reads_and_empty_rows |
| libsql-only | portable_read_test | libsql_bound_reads_and_empty_rows |
| lancedb-smoke | portable_read_test | lance_bound_reads_and_empty_rows |
| default | facade_only_read_test | shared_read_compiles_with_facade_only |
