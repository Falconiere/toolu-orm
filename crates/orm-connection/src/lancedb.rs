//! Startup for an embedded DuckDB connection with the pinned Lance extension.

use duckdb::Connection;
use std::path::Path;

mod alter;
mod column_rules;
mod namespace;
mod schema;
mod session;
mod session_row;
mod sql;
mod transaction;
mod value;
mod vector;

pub use namespace::{LanceColumn, LanceColumnType, LanceNamespace, LanceNamespaceError};
pub use session::LanceDbConnection;
pub use value::{LanceValueError, to_duckdb_params};

const DUCKDB_VERSION: &str = "v1.5.5";
const LANCE_VERSION: &str = "2f167ea";

fn checked_extension_path(path: &Path) -> Result<&str, LanceStartupError> {
  let utf8_path = path.to_str().ok_or_else(|| {
    LanceStartupError::LanceDependencyUnavailable("lance extension path is not valid UTF-8".into())
  })?;
  if utf8_path.contains('\\') || utf8_path.contains('\0') {
    return Err(LanceStartupError::LanceDependencyUnavailable(
      "lance extension path contains an unsupported backslash or NUL".into(),
    ));
  }
  if !path.is_file() {
    return Err(LanceStartupError::LanceDependencyUnavailable(format!(
      "lance extension file is unavailable: {}",
      path.display()
    )));
  }
  Ok(utf8_path)
}

/// Startup failures before a Lance namespace or table can be touched.
#[derive(Debug, thiserror::Error)]
pub enum LanceStartupError {
  /// Embedded DuckDB could not be opened.
  #[error("DuckDbOpen: {0}")]
  DuckDbOpen(#[source] duckdb::Error),

  /// The local Lance extension is absent, incompatible, or could not load.
  #[error("LanceDependencyUnavailable: {0}")]
  LanceDependencyUnavailable(String),
}

/// An in-memory DuckDB connection with the pinned Lance extension loaded.
///
/// Startup does not attach a Lance directory or create any tables. Call
/// [`Self::attach`] to select a local directory for unqualified table SQL.
pub struct LanceConnection {
  connection: Connection,
}

impl LanceConnection {
  /// Open embedded DuckDB and load a previously provisioned local extension.
  ///
  /// The caller owns artifact download and caching. This method verifies the
  /// DuckDB engine and the loaded Lance build on every new connection.
  /// It disables DuckDB's `filter_pushdown` optimization for this pinned build:
  /// Lance DELETE otherwise mis-maps pushed filters and can delete extra rows.
  /// This session-wide correctness workaround can reduce query performance;
  /// callers must not re-enable that optimizer on the pinned extension.
  ///
  /// # Errors
  ///
  /// Returns [`LanceStartupError::DuckDbOpen`] if DuckDB cannot open, or
  /// [`LanceStartupError::LanceDependencyUnavailable`] for an absent or
  /// incompatible extension or a failed safety configuration. No namespace or
  /// table is changed on failure.
  pub fn open(extension_path: impl AsRef<Path>) -> Result<Self, LanceStartupError> {
    let utf8_path = checked_extension_path(extension_path.as_ref())?;

    let connection = Connection::open_in_memory().map_err(LanceStartupError::DuckDbOpen)?;
    let engine: String = connection
      .query_row("SELECT version()", [], |row| row.get(0))
      .map_err(|error| {
        LanceStartupError::LanceDependencyUnavailable(format!("DuckDB version: {error}"))
      })?;
    if engine != DUCKDB_VERSION {
      return Err(LanceStartupError::LanceDependencyUnavailable(format!(
        "lance requires DuckDB {DUCKDB_VERSION}, found {engine}"
      )));
    }

    let literal = format!("'{}'", utf8_path.replace('\'', "''"));
    connection
      .execute(&format!("LOAD {literal}"), [])
      .map_err(|error| {
        LanceStartupError::LanceDependencyUnavailable(format!("lance extension load: {error}"))
      })?;

    let (version, loaded): (String, bool) = connection
      .query_row(
        "SELECT extension_version, loaded FROM duckdb_extensions() WHERE extension_name = 'lance'",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
      )
      .map_err(|error| {
        LanceStartupError::LanceDependencyUnavailable(format!("lance extension metadata: {error}"))
      })?;
    if version != LANCE_VERSION || !loaded {
      return Err(LanceStartupError::LanceDependencyUnavailable(format!(
        "lance extension version mismatch: expected loaded {LANCE_VERSION}, found {version}, loaded={loaded}"
      )));
    }

    // Lance 2f167ea's DELETE planner feeds LogicalGet table filters into a
    // scan-relative column mapper. Non-leading columns can lose their predicate
    // or exchange values. Keep expression filters intact until the pin changes.
    connection
      .execute_batch("SET disabled_optimizers = 'filter_pushdown'")
      .map_err(|error| {
        LanceStartupError::LanceDependencyUnavailable(format!(
          "lance DELETE filter safety configuration: {error}"
        ))
      })?;

    Ok(Self { connection })
  }

  /// Borrow the loaded DuckDB connection for SQL preparation and execution.
  #[must_use]
  pub fn connection(&self) -> &Connection {
    &self.connection
  }

  /// Attach an existing local Lance directory and select it for unqualified SQL.
  ///
  /// # Errors
  ///
  /// Returns [`LanceNamespaceError`] when the directory or namespace is invalid,
  /// or when DuckDB cannot attach or select the catalog. No table is created.
  pub fn attach(
    self,
    directory: impl AsRef<Path>,
    namespace: &str,
  ) -> Result<LanceNamespace, LanceNamespaceError> {
    LanceNamespace::attach(self.connection, directory.as_ref(), namespace)
  }
}
