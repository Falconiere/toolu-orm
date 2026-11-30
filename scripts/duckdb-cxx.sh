#!/usr/bin/env bash
set -euo pipefail

# cc-rs passes the source last. Leave probes and other crates in their original directory.
source_file=${!#}
if [[ ${OUT_DIR:-} != */build/libduckdb-sys-*/out || $source_file != "$OUT_DIR"/duckdb/* ]]; then
  exec c++ "$@"
fi

# Preserve the crate-relative include before moving into the extracted source tree.
args=()
for arg in "$@"; do
  case "$arg" in
    duckdb) args+=("$PWD/duckdb") ;;
    -Iduckdb) args+=("-I$PWD/duckdb") ;;
    *) args+=("$arg") ;;
  esac
done

# Cargo gives each feature set a different OUT_DIR. Relative paths share ccache entries.
export CCACHE_BASEDIR="$OUT_DIR"
cd "$OUT_DIR"
exec ccache c++ "${args[@]}"
