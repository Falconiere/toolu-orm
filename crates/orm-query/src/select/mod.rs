//! SELECT builders, including [`SelectBuilder`](crate::select::SelectBuilder)
//! and [`Cte`](crate::select::Cte).

mod builder;
mod compound;
mod count_exists;
mod cte;
mod grouping;
mod join_clause;
mod knn;
mod lance_top_k;
mod ordering;
mod portable_execute;
mod projection;
/// Relation-aware SELECT builder.
pub mod relational;
mod row_limit;
mod source;
mod statement;
mod vector_top_k;

use crate::where_clause::cfg_single_backend;

cfg_single_backend! {
  mod executor_fetch;
}

pub use builder::SelectBuilder;
pub use cte::Cte;
pub use lance_top_k::{is_numeric_list, lance_l2_top_k_sql};
pub use relational::{RelationColumn, RelationConfig, RelationalSelectBuilder};
