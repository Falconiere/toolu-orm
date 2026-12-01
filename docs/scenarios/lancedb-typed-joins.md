# Typed INNER and LEFT joins on Lance

The existing `SelectBuilder::join` and `left_join` methods run through
`fetch_all_on` on an attached Lance namespace. Both tables may have an `id`:
`TableRef` aliases and `column_as` give each decoded field a distinct name.

The real-data test joins three parents to two groups. INNER JOIN returns the
two matched parents. LEFT JOIN keeps all three when a bound group-label
predicate stays in `ON`; the rejected and missing matches decode as `None`.
Moving that predicate to `WHERE` returns only the accepted parent. The
builder uses the connection's Lance dialect and the existing `query_map` path.

## Tests

| Lane | Binary | Test |
| --- | --- | --- |
| lancedb-smoke | lance_joins_test | typed_inner_and_left_joins_preserve_qualified_rows_and_on_semantics |
