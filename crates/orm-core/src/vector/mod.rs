//! Dimension-checked finite f32 vectors with backend-specific codecs.
mod hit;
#[cfg(feature = "postgres")]
mod postgres;
#[cfg(feature = "rusqlite")]
mod sqlite;
mod top_k;
mod typed;
mod value;

pub use hit::L2Hit;
pub use top_k::L2TopK;
pub use typed::Vector;
pub use value::VectorValue;
