# Lance CTE and nested reads

`SelectBuilder` uses its existing SQL composition and shared `fetch_all_on`
path with an attached Lance namespace. A CTE's bound score threshold precedes
the outer predicate and the nested `IN` query's bound label. A correlated
`EXISTS` checks a second table, and a missing inner match excludes every row.

The grouped result can also be counted with `to_count_sql_for(Dialect::Lance)`:
its distinct SELECT becomes a derived table, while the CTE remains outside the
count wrapper. The real-data tests assert SQL placeholders, parameter values,
typed IDs, empty inner results, and the final count. Set operations are covered
separately by issue #172.

## Tests

| Lane | Binary | Test |
| --- | --- | --- |
| lancedb-smoke | lance_composition_test | cte_and_in_subquery_bind_in_sql_order_and_fetch_typed_rows |
| lancedb-smoke | lance_composition_test | correlated_exists_filters_matches_and_empty_inner_results |
| lancedb-smoke | lance_composition_test | derived_table_count_preserves_cte_and_nested_binds |
