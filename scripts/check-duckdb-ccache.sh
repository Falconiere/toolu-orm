#!/usr/bin/env bash
# A restored Cargo target can skip native builds entirely. Exercise one cache hit in isolation.
set -euo pipefail

launcher="$(cd "$(dirname "$0")" && pwd)/duckdb-cxx.sh"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cd "$tmp"
export CCACHE_DIR="$PWD/cache"

mkdir duckdb
echo 'constexpr int answer = 42;' > duckdb/probe.hpp
for variant in first second; do
  export OUT_DIR="$PWD/build/libduckdb-sys-$variant/out"
  mkdir -p "$OUT_DIR/duckdb"
  printf '#include "probe.hpp"\nstatic_assert(answer == 42, "header mismatch");\n' > "$OUT_DIR/duckdb/probe.cpp"
  "$launcher" -I duckdb -o "$OUT_DIR/probe.o" -c "$OUT_DIR/duckdb/probe.cpp"
done

ccache --print-stats | awk '
  $1 == "direct_cache_hit" || $1 == "preprocessed_cache_hit" { hits += $2 }
  END { if (hits != 1) { print "expected one cache hit, got " hits + 0 > "/dev/stderr"; exit 1 } }
'
