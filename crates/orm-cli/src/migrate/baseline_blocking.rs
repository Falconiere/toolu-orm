//! Blocking baseline APIs over [`DbConnectionBlocking`].

use toolu_orm_connection::DbConnectionBlocking;
use toolu_orm_core::dialect::Dialect;

use super::baseline::{entries_through, named_entries, read_journal};
use super::error::MigrateError;
use super::store::{
  ensure_migrations_table_blocking, get_applied_migrations_blocking, record_migration_blocking,
};
use super::transaction_blocking::{begin, commit, rollback_after};

/// Blocking twin of [`super::mark_applied`].
///
/// # Errors
///
/// Same as [`super::mark_applied`].
pub fn mark_applied_blocking(
  conn: &impl DbConnectionBlocking,
  migrations_dir: &str,
  names: &[&str],
  dialect: Dialect,
) -> Result<u32, MigrateError> {
  let journal = read_journal(migrations_dir)?;

  let selected = named_entries(&journal, names)?;
  record_all(conn, &selected, dialect)
}

/// Blocking twin of [`super::mark_applied_through`].
///
/// # Errors
///
/// Same as [`super::mark_applied_through`].
pub fn mark_applied_through_blocking(
  conn: &impl DbConnectionBlocking,
  migrations_dir: &str,
  last_name: &str,
  dialect: Dialect,
) -> Result<u32, MigrateError> {
  let journal = read_journal(migrations_dir)?;

  let selected = entries_through(&journal, last_name)?;
  record_all(conn, &selected, dialect)
}

/// Records `(name, hash)` pairs in one transaction, skipping those already in
/// `_migrations`. Shared by directory and embedded blocking baseline twins.
pub(super) fn record_all(
  conn: &impl DbConnectionBlocking,
  entries: &[(&str, &str)],
  dialect: Dialect,
) -> Result<u32, MigrateError> {
  ensure_migrations_table_blocking(conn, dialect)?;

  begin(conn)?;

  let mut count: u32 = 0;
  let result = (|| {
    let applied = get_applied_migrations_blocking(conn)?;
    for &(name, hash) in entries {
      if applied.iter().any(|recorded| recorded == name) {
        continue;
      }
      record_migration_blocking(conn, name, hash, dialect)?;
      count += 1;
    }
    Ok(())
  })();

  if let Err(e) = result {
    return Err(rollback_after(conn, e));
  }

  commit(conn)?;
  Ok(count)
}
