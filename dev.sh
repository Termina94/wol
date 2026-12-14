#!/bin/sh
set -eu

mkdir -p site/style
cargo build --lib --target wasm32-unknown-unknown --release --no-default-features --features hydrate
rm -rf site/pkg.next
mkdir -p site/pkg.next
wasm-bindgen target/wasm32-unknown-unknown/release/wol.wasm --target web --out-dir site/pkg.next
cp site/pkg.next/wol_bg.wasm site/pkg.next/wol.wasm
rm -rf site/pkg.old
mv site/pkg site/pkg.old 2>/dev/null || true
mv site/pkg.next site/pkg
rm -rf site/pkg.old
cp style/main.css site/style/main.css

LEPTOS_SITE_ROOT="${LEPTOS_SITE_ROOT:-site}" \
LEPTOS_OUTPUT_NAME="${LEPTOS_OUTPUT_NAME:-wol}" \
LEPTOS_SITE_ADDR="${LEPTOS_SITE_ADDR:-127.0.0.1:3000}" \
WOL_DATA_PATH="${WOL_DATA_PATH:-data/pcs.json}" \
cargo run --release --features ssr
