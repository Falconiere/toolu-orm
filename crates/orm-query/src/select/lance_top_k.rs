//! Exact Lance L2 search for a checked [`L2TopK`](toolu_orm_core::vector::L2TopK).

use toolu_orm_core::alias::quote_ident;
use toolu_orm_core::error::DbCoreError;
use toolu_orm_core::vector::{L2TopK, VectorValue};

/// Render one exact `lance_vector_search` for `request`.
///
/// The dataset and vector column are the request's table and column, as SQL
/// string literals. The query vector is [`VectorValue::array_text`] cast to
/// `FLOAT[N]`, because the pinned DuckDB driver cannot bind a container.
/// `k` is the request's positive limit. `use_index = false` is the extension's
/// exact path. The statement projects the requested columns and `_distance`
/// as `distance`, nearest first. It binds nothing: pass an empty parameter
/// list to `query_map`.
///
/// # Errors
///
/// Returns [`DbCoreError::InvalidParameter`] when a projected name collides
/// with `distance` or `_distance`, or when the array text is not a numeric list.
pub fn lance_l2_top_k_sql<const N: usize>(request: &L2TopK<N>) -> Result<String, DbCoreError> {
  if request
    .projection()
    .iter()
    .any(|name| conflicts_with_distance(name))
  {
    return Err(refused(
      "projected column distance conflicts with the Lance result distance",
    ));
  }
  let dim =
    u32::try_from(N).map_err(|error| refused(&format!("dimension exceeds u32: {error}")))?;
  let literal = VectorValue::new(request.query().as_slice(), dim)?.array_text();
  if !is_numeric_list(&literal) {
    return Err(refused("vector array text is not a numeric list"));
  }
  let mut selected: Vec<String> = request
    .projection()
    .iter()
    .copied()
    .map(quote_ident)
    .collect();
  selected.push("\"_distance\" AS \"distance\"".to_owned());
  let column = request.column();
  Ok(format!(
    "SELECT {} FROM lance_vector_search({}, {}, {literal}::FLOAT[{dim}], k = {}, use_index = false) ORDER BY \"_distance\" ASC",
    selected.join(", "),
    sql_string(column.table),
    sql_string(column.name),
    request.k(),
  ))
}

fn conflicts_with_distance(name: &str) -> bool {
  name.eq_ignore_ascii_case("distance") || name.eq_ignore_ascii_case("_distance")
}

fn is_numeric_list(literal: &str) -> bool {
  let Some(inner) = literal
    .strip_prefix('[')
    .and_then(|rest| rest.strip_suffix(']'))
  else {
    return false;
  };
  !inner.is_empty()
    && inner
      .chars()
      .all(|character| matches!(character, '0'..='9' | '.' | '-' | '+' | 'e' | 'E' | ','))
}

fn sql_string(value: &str) -> String {
  format!("'{}'", value.replace('\'', "''"))
}

fn refused(reason: &str) -> DbCoreError {
  DbCoreError::InvalidParameter {
    kind: "top-k",
    reason: reason.to_owned(),
  }
}
