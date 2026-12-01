#!/usr/bin/env bash
# Run the pinned Rust DuckDB-Lance SQL capability probes.
set -euo pipefail

cd "$(dirname "$0")/.."

dependency_error() {
  printf 'LanceDependencyUnavailable: %s\n' "$1" >&2
  exit 1
}

case "$(uname -s)/$(uname -m)" in
  Darwin/arm64)
    platform=osx_arm64
    platform_version=$(sw_vers -productVersion)
    expected=9c4e51633101be4e51d6a790859a2464d115784eda767608708e23ea5e955b19
    ;;
  Linux/x86_64)
    platform=linux_amd64
    if [[ ! -r /etc/os-release ]]; then
      dependency_error "cannot read Linux OS release metadata"
    fi
    platform_version=$(source /etc/os-release && printf '%s' "${VERSION_ID:-}") || \
      dependency_error "cannot read Linux OS release metadata"
    if [[ -z "$platform_version" ]]; then
      dependency_error "Linux OS release version is missing"
    fi
    expected=cae58f5c0831454b44b973875d0d457bf96574b0c629875b732ef4578fb07080
    ;;
  Linux/aarch64|Linux/arm64)
    platform=linux_arm64
    if [[ ! -r /etc/os-release ]]; then
      dependency_error "cannot read Linux OS release metadata"
    fi
    platform_version=$(source /etc/os-release && printf '%s' "${VERSION_ID:-}") || \
      dependency_error "cannot read Linux OS release metadata"
    if [[ -z "$platform_version" ]]; then
      dependency_error "Linux OS release version is missing"
    fi
    expected=9592a76d4b24bc1cdd801afe436bc76998f6b99184162153edbb77431f2b5e56
    ;;
  *)
    dependency_error "lance extension has no pinned artifact for $(uname -s)/$(uname -m)"
    ;;
esac

artifact_dir=$(mktemp -d) || dependency_error "cannot create temporary artifact directory"
trap 'rm -rf "$artifact_dir"' EXIT
url="https://extensions.duckdb.org/v1.5.5/$platform/lance.duckdb_extension.gz"
compressed="$artifact_dir/lance.duckdb_extension.gz"
extension="$artifact_dir/lance.duckdb_extension"

printf 'Lance smoke platform: %s/%s (%s), OS version %s\n' \
  "$(uname -s)" "$(uname -m)" "$platform" "$platform_version"
if ! curl --fail --location --silent --show-error --connect-timeout 10 --max-time 180 \
  "$url" --output "$compressed"; then
  dependency_error "cannot download pinned lance extension from $url"
fi
if ! checksum=$(shasum -a 256 "$compressed"); then
  dependency_error "cannot hash pinned lance extension"
fi
actual=${checksum%% *}
if [[ "$actual" != "$expected" ]]; then
  dependency_error "lance extension checksum mismatch: expected $expected, found $actual"
fi
if ! gzip -dc "$compressed" > "$extension"; then
  dependency_error "cannot decompress pinned lance extension"
fi

printf 'Lance extension SHA-256: %s\n' "$actual"
cargo fmt --manifest-path probes/lancedb/Cargo.toml -- --check
cargo clippy --manifest-path probes/lancedb/Cargo.toml --locked --all-targets -- -D warnings
cargo fmt -p toolu-orm-connection -- --check
cargo clippy -p toolu-orm-connection --no-default-features --features lancedb --all-targets -- -D warnings
cargo clippy -p toolu-orm-facade-consumer --no-default-features --features lancedb --all-targets -- -D warnings

if ! listed=$(cargo nextest list --manifest-path probes/lancedb/Cargo.toml --locked --color never); then
  printf 'lancedb-smoke: cannot list Rust tests\n' >&2
  exit 1
fi
actual=$(printf '%s\n' "$listed" | awk '
  /^toolu-orm-lancedb-probe::lancedb_(smoke|capability|select_matrix|dml_matrix)_test / {
    sub(/^toolu-orm-lancedb-probe::/, "")
    print
  }
' | sort)
documented=$(awk -F'|' '
  $2 ~ /^[[:space:]]*lancedb-(smoke|matrix)[[:space:]]*$/ {
    gsub(/^[[:space:]]+|[[:space:]]+$/, "", $3)
    gsub(/^[[:space:]]+|[[:space:]]+$/, "", $4)
    print $3 " " $4
  }
' docs/scenarios/lancedb-rust-smoke.md docs/scenarios/lancedb-ddl-constraints-search.md \
  docs/scenarios/lancedb-sql-matrix.md | sort)
if [[ -z "$actual" || -z "$documented" ]] || \
  ! diff -u <(printf '%s\n' "$documented") <(printf '%s\n' "$actual"); then
  printf 'lancedb-smoke: scenario docs and Rust test names differ\n' >&2
  exit 1
fi

if ! listed=$(cargo nextest list -p toolu-orm-connection \
  --no-default-features --features lancedb --color never); then
  printf 'lancedb-smoke: cannot list production startup tests\n' >&2
  exit 1
fi
actual=$(printf '%s\n' "$listed" | awk '
  /^toolu-orm-connection::lancedb_startup_test / {
    sub(/^toolu-orm-connection::/, "")
    print
  }
' | sort)
documented=$(awk -F'|' '
  $2 ~ /^[[:space:]]*lancedb-smoke[[:space:]]*$/ && \
  $3 ~ /^[[:space:]]*lancedb_startup_test[[:space:]]*$/ {
    gsub(/^[[:space:]]+|[[:space:]]+$/, "", $3)
    gsub(/^[[:space:]]+|[[:space:]]+$/, "", $4)
    print $3 " " $4
  }
' docs/scenarios/lancedb-extension-startup.md | sort)
if [[ -z "$actual" || -z "$documented" ]] || \
  ! diff -u <(printf '%s\n' "$documented") <(printf '%s\n' "$actual"); then
  printf 'lancedb-smoke: production startup scenario docs and test names differ\n' >&2
  exit 1
fi

actual=$(printf '%s\n' "$listed" | awk '
  /^toolu-orm-connection::lancedb_namespace_test / {
    sub(/^toolu-orm-connection::/, "")
    print
  }
' | sort)
documented=$(awk -F'|' '
  $2 ~ /^[[:space:]]*lancedb-smoke[[:space:]]*$/ && \
  $3 ~ /^[[:space:]]*lancedb_namespace_test[[:space:]]*$/ {
    gsub(/^[[:space:]]+|[[:space:]]+$/, "", $3)
    gsub(/^[[:space:]]+|[[:space:]]+$/, "", $4)
    print $3 " " $4
  }
' docs/scenarios/lancedb-namespace-lifecycle.md | sort)
if [[ -z "$actual" || -z "$documented" ]] || \
  ! diff -u <(printf '%s\n' "$documented") <(printf '%s\n' "$actual"); then
  printf 'lancedb-smoke: production namespace scenario docs and test names differ\n' >&2
  exit 1
fi

actual=$(printf '%s\n' "$listed" | awk '
  /^toolu-orm-connection::lancedb_value_test / {
    sub(/^toolu-orm-connection::/, "")
    print
  }
' | sort)
documented=$(awk -F'|' '
  $2 ~ /^[[:space:]]*lancedb-smoke[[:space:]]*$/ && \
  $3 ~ /^[[:space:]]*lancedb_value_test[[:space:]]*$/ {
    gsub(/^[[:space:]]+|[[:space:]]+$/, "", $3)
    gsub(/^[[:space:]]+|[[:space:]]+$/, "", $4)
    print $3 " " $4
  }
' docs/scenarios/lancedb-scalar-binding.md | sort)
if [[ -z "$actual" || -z "$documented" ]] || \
  ! diff -u <(printf '%s\n' "$documented") <(printf '%s\n' "$actual"); then
  printf 'lancedb-smoke: production scalar binding scenario docs and test names differ\n' >&2
  exit 1
fi

actual=$(printf '%s\n' "$listed" | awk '
  /^toolu-orm-connection::lancedb_dbconnection_test / {
    sub(/^toolu-orm-connection::/, "")
    print
  }
' | sort)
documented=$(awk -F'|' '
  $2 ~ /^[[:space:]]*lancedb-smoke[[:space:]]*$/ && \
  $3 ~ /^[[:space:]]*lancedb_dbconnection_test[[:space:]]*$/ {
    gsub(/^[[:space:]]+|[[:space:]]+$/, "", $3)
    gsub(/^[[:space:]]+|[[:space:]]+$/, "", $4)
    print $3 " " $4
  }
' docs/scenarios/lancedb-dbconnection.md | sort)
if [[ -z "$actual" || -z "$documented" ]] || \
  ! diff -u <(printf '%s\n' "$documented") <(printf '%s\n' "$actual"); then
  printf 'lancedb-smoke: DbConnection scenario docs and test names differ\n' >&2
  exit 1
fi

actual=$(printf '%s\n' "$listed" | awk '
  /^toolu-orm-connection::lancedb_row_test / {
    sub(/^toolu-orm-connection::/, "")
    print
  }
' | sort)
documented=$(awk -F'|' '
  $2 ~ /^[[:space:]]*lancedb-smoke[[:space:]]*$/ && \
  $3 ~ /^[[:space:]]*lancedb_row_test[[:space:]]*$/ {
    gsub(/^[[:space:]]+|[[:space:]]+$/, "", $3)
    gsub(/^[[:space:]]+|[[:space:]]+$/, "", $4)
    print $3 " " $4
  }
' docs/scenarios/lancedb-scalar-decoding.md | sort)
if [[ -z "$actual" || -z "$documented" ]] || \
  ! diff -u <(printf '%s\n' "$documented") <(printf '%s\n' "$actual"); then
  printf 'lancedb-smoke: scalar decoding scenario docs and test names differ\n' >&2
  exit 1
fi

if ! listed_consumer=$(cargo nextest list -p toolu-orm-facade-consumer \
  --no-default-features --features lancedb --color never); then
  printf 'lancedb-smoke: cannot list facade-only Lance tests\n' >&2
  exit 1
fi
actual=$(printf '%s\n' "$listed_consumer" | awk '
  /^toolu-orm-facade-consumer::facade_only_lance_(session|schema|alter)_test / {
    sub(/^toolu-orm-facade-consumer::/, "")
    print
  }
' | sort)
documented=$(awk -F'|' '
  $2 ~ /^[[:space:]]*lancedb-smoke[[:space:]]*$/ && \
  $3 ~ /^[[:space:]]*facade_only_lance_(session|schema|alter)_test[[:space:]]*$/ {
    gsub(/^[[:space:]]+|[[:space:]]+$/, "", $3)
    gsub(/^[[:space:]]+|[[:space:]]+$/, "", $4)
    print $3 " " $4
  }
' docs/scenarios/lancedb-dbconnection.md docs/scenarios/lancedb-schema-create.md \
  docs/scenarios/lancedb-schema-alter.md | sort)
if [[ -z "$actual" || -z "$documented" ]] || \
  ! diff -u <(printf '%s\n' "$documented") <(printf '%s\n' "$actual"); then
  printf 'lancedb-smoke: facade-only Lance scenario docs and test names differ\n' >&2
  exit 1
fi

LANCE_EXTENSION_PATH="$extension" cargo nextest run \
  --manifest-path probes/lancedb/Cargo.toml --locked --success-output immediate
LANCE_EXTENSION_PATH="$extension" cargo nextest run \
  -p toolu-orm-connection --no-default-features --features lancedb \
  -E 'binary(lancedb_startup_test)' --success-output immediate
LANCE_EXTENSION_PATH="$extension" cargo nextest run \
  -p toolu-orm-connection --no-default-features --features lancedb \
  -E 'binary(lancedb_namespace_test)' --success-output immediate
LANCE_EXTENSION_PATH="$extension" cargo nextest run \
  -p toolu-orm-connection --no-default-features --features lancedb \
  -E 'binary(lancedb_value_test)' --success-output immediate
LANCE_EXTENSION_PATH="$extension" cargo nextest run \
  -p toolu-orm-connection --no-default-features --features lancedb \
  -E 'binary(lancedb_dbconnection_test)' --success-output immediate
cargo nextest run -p toolu-orm-facade-consumer \
  --no-default-features --features lancedb \
  -E 'binary(facade_only_lance_session_test)' --success-output immediate
LANCE_EXTENSION_PATH="$extension" cargo nextest run \
  -p toolu-orm-facade-consumer --no-default-features --features lancedb \
  --test facade_only_lance_schema_test --success-output immediate
LANCE_EXTENSION_PATH="$extension" cargo nextest run \
  -p toolu-orm-facade-consumer --no-default-features --features lancedb \
  --test facade_only_lance_alter_test --success-output immediate

LANCE_EXTENSION_PATH="$extension" cargo nextest run \
  -p toolu-orm-connection --no-default-features --features lancedb \
  -E 'binary(lancedb_row_test)' --success-output immediate

# Keep shared Lance query scenarios registered in the real extension lane.
listed_queries=$(cargo nextest list -p toolu-orm-query --features lancedb \
  --test portable_read_test --test lance_joins_test --test lance_composition_test --test portable_write_test --test lance_update_test --test lance_delete_test --test lance_merge_test --test lance_fts_test --test lance_l2_search_test --test lance_grouping_test --color never)
actual=$(printf '%s\n' "$listed_queries" | awk '
  /^toolu-orm-query::(portable_read_test|lance_joins_test|lance_composition_test|portable_write_test|lance_update_test|lance_delete_test|lance_merge_test|lance_fts_test|lance_l2_search_test|lance_grouping_test) / {
    sub(/^toolu-orm-query::/, "")
    print
  }
' | sort)
documented=$(awk -F'|' '
  $2 ~ /^[[:space:]]*lancedb-smoke[[:space:]]*$/ && \
  $3 ~ /^[[:space:]]*(portable_read_test|lance_joins_test|lance_composition_test|portable_write_test|lance_update_test|lance_delete_test|lance_merge_test|lance_fts_test|lance_l2_search_test|lance_grouping_test)[[:space:]]*$/ {
    gsub(/^[[:space:]]+|[[:space:]]+$/, "", $3)
    gsub(/^[[:space:]]+|[[:space:]]+$/, "", $4)
    print $3 " " $4
  }
' docs/scenarios/portable-reads.md docs/scenarios/portable-writes.md \
  docs/scenarios/lancedb-full-text-search.md docs/scenarios/lancedb-typed-joins.md docs/scenarios/lancedb-cte-nested.md docs/scenarios/portable-l2-top-k.md \
  docs/scenarios/distinct-and-grouping.md | sort)
if [[ -z "$actual" || -z "$documented" ]] || \
  ! diff -u <(printf '%s\n' "$documented") <(printf '%s\n' "$actual"); then
  printf 'lancedb-smoke: shared query scenario docs and test names differ\n' >&2
  exit 1
fi

# Shared query builders must execute against the attached Lance catalog.
cargo clippy -p toolu-orm-query --no-default-features --features lancedb \
  --lib --test portable_read_test --test lance_joins_test --test lance_composition_test --test portable_write_test --test lance_update_test --test lance_delete_test --test lance_merge_test --test lance_fts_test --test lance_l2_search_test --test lance_grouping_test -- -D warnings
LANCE_EXTENSION_PATH="$extension" cargo nextest run \
  -p toolu-orm-query --no-default-features --features lancedb \
  --test portable_read_test --test lance_joins_test --test lance_composition_test --test portable_write_test --test lance_update_test --test lance_delete_test --test lance_merge_test --test lance_fts_test --test lance_l2_search_test --test lance_grouping_test --success-output immediate
cargo clippy -p toolu-orm-query --no-default-features --features postgres,rusqlite,lancedb \
  --lib --test portable_read_test --test lance_joins_test --test lance_composition_test --test lance_update_test --test lance_delete_test --test lance_merge_test --test lance_fts_test --test lance_grouping_test -- -D warnings
LANCE_EXTENSION_PATH="$extension" cargo nextest run \
  -p toolu-orm-query --no-default-features --features postgres,rusqlite,lancedb \
  --test portable_read_test --test lance_joins_test --test lance_composition_test --test lance_update_test --test lance_delete_test --test lance_merge_test --test lance_fts_test --test lance_grouping_test --success-output immediate
cargo nextest run -p toolu-orm-facade-consumer --features lancedb \
  --test facade_only_write_test

# Checked portable vectors must store and decode native Lance FLOAT[N].
listed_vectors=$(cargo nextest list -p toolu-orm-connection --no-default-features \
  --features lancedb --test portable_vector_test --color never)
actual=$(printf '%s\n' "$listed_vectors" | awk '
  /^toolu-orm-connection::portable_vector_test / {
    sub(/^toolu-orm-connection::/, "")
    print
  }
' | sort)
documented=$(awk -F'|' '
  $2 ~ /^[[:space:]]*lancedb-smoke[[:space:]]*$/ && \
  $3 ~ /^[[:space:]]*portable_vector_test[[:space:]]*$/ {
    gsub(/^[[:space:]]+|[[:space:]]+$/, "", $3)
    gsub(/^[[:space:]]+|[[:space:]]+$/, "", $4)
    print $3 " " $4
  }
' docs/scenarios/portable-vectors.md | sort)
if [[ -z "$actual" || -z "$documented" ]] || \
  ! diff -u <(printf '%s\n' "$documented") <(printf '%s\n' "$actual"); then
  printf 'lancedb-smoke: portable vector scenario docs and test names differ\n' >&2
  exit 1
fi
LANCE_EXTENSION_PATH="$extension" cargo nextest run -p toolu-orm-connection \
  --no-default-features --features lancedb --test portable_vector_test

# Every Lance-enabled derive shape must decode persisted rows through the facade.
actual=$(printf '%s\n' "$listed_consumer" | awk '
  /^toolu-orm-facade-consumer::facade_only_lance_from_row_test / {
    sub(/^toolu-orm-facade-consumer::/, "")
    print
  }
' | sort)
documented=$(awk -F'|' '
  $2 ~ /^[[:space:]]*lancedb-smoke[[:space:]]*$/ && \
  $3 ~ /^[[:space:]]*facade_only_lance_from_row_test[[:space:]]*$/ {
    gsub(/^[[:space:]]+|[[:space:]]+$/, "", $3)
    gsub(/^[[:space:]]+|[[:space:]]+$/, "", $4)
    print $3 " " $4
  }
' docs/scenarios/from-row-derive.md | sort)
if [[ -z "$actual" || -z "$documented" ]] || \
  ! diff -u <(printf '%s\n' "$documented") <(printf '%s\n' "$actual"); then
  printf 'lancedb-smoke: facade-only derive scenario docs and test names differ\n' >&2
  exit 1
fi
# libsql-ffi and libsqlite3-sys each bundle SQLite, so a linked binary with
# both libsql and rusqlite fails with duplicate sqlite3_* symbols on Linux.
# Those two subsets stay compile-checked by scripts/check-derive-matrix.sh.
for drivers in lancedb lancedb,postgres lancedb,libsql lancedb,rusqlite \
  lancedb,postgres,libsql lancedb,postgres,rusqlite; do
  LANCE_EXTENSION_PATH="$extension" cargo nextest run \
    -p toolu-orm-facade-consumer --no-default-features --features "$drivers" \
    --test facade_only_lance_from_row_test --success-output immediate
done
