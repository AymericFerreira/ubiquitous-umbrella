#!/bin/sh
# Builds the Rust crate in crates/wasm for the page. The result is in web/wasm/.
set -eu
cd "$(dirname "$0")/../.."

wanted=$(sed -n 's/^wasm-bindgen = "=\(.*\)"$/\1/p' crates/wasm/Cargo.toml)
found=$(wasm-bindgen --version 2>/dev/null | cut -d ' ' -f 2 || true)
if [ "$found" != "$wanted" ]; then
    echo "This needs wasm-bindgen $wanted, not \"$found\". Install it with:" >&2
    echo "  cargo install wasm-bindgen-cli --version $wanted --locked" >&2
    exit 1
fi

target=${CARGO_TARGET_DIR:-target}
cargo build --release --locked --target wasm32-unknown-unknown -p ubiquitous-umbrella-wasm
wasm-bindgen --target web --remove-name-section --remove-producers-section \
    --out-dir web/wasm "$target/wasm32-unknown-unknown/release/umbrella_wasm.wasm"
