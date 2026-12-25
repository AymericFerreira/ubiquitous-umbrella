#!/bin/sh
# Builds the Rust library. Makevars runs it in src/.
# The argument is the Rust target. Without it, Rust uses its default.
set -e

PATH="$PATH:$HOME/.cargo/bin"
if ! command -v cargo > /dev/null || ! command -v rustc > /dev/null; then
  echo "This package needs Rust 1.88 or newer. Install it from https://rustup.rs" >&2
  exit 1
fi
cargo --version
rustc --version

# In the repository, use the original files. A source package has a copy.
rust=../../..
if [ ! -f "$rust/crates/c/Cargo.toml" ]; then
  rust=rust
fi
if [ ! -f "$rust/crates/c/Cargo.toml" ]; then
  echo "The Rust files are missing. Run 'Rscript bootstrap.R' before 'R CMD build'." >&2
  exit 1
fi

# CRAN allows at most 2 jobs.
cargo rustc --release --locked --jobs 2 --lib --crate-type staticlib \
  --manifest-path "$rust/crates/c/Cargo.toml" --target-dir target ${1:+--target "$1"}
