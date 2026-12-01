#!/usr/bin/env bash
set -euo pipefail

out="${1:-dist}"
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

# The CLI has to match the wasm-bindgen crate version in Cargo.lock exactly.
version=$(awk '/^name = "wasm-bindgen"$/ {getline; gsub(/"/, "", $3); print $3}' Cargo.lock)
bindgen="${CARGO_HOME:-$HOME/.cargo}/bin/wasm-bindgen"
if ! "$bindgen" --version 2>/dev/null | grep -qx "wasm-bindgen $version"; then
  cargo install wasm-bindgen-cli --version "$version" --locked
fi

cargo build -p client --target wasm32-unknown-unknown --release

rm -rf "$out"
mkdir -p "$out"
"$bindgen" --target web --no-typescript --out-dir "$out" target/wasm32-unknown-unknown/release/client.wasm
wasm-opt -Oz \
  --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext \
  --enable-reference-types --enable-mutable-globals \
  -o "$out/client_bg.wasm" "$out/client_bg.wasm"
cp src/client/index.html "$out/"

for f in "$out"/*.wasm "$out"/*.js "$out"/*.html; do
  brotli -f -q 11 -o "$f.br" "$f"
  gzip -f -k -9 "$f"
done

ls -l "$out"
