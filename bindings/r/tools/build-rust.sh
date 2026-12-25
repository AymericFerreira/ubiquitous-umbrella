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

# From 1.101, Rust for Windows needs the linker of Binutils 2.44 or newer.
# With an older one the build works, but R crashes at the first call.
# See https://github.com/rust-lang/rust/pull/159021
if [ -n "$1" ]; then
  rust_minor=$(rustc --version | sed 's/^rustc 1\.\([0-9]*\).*/\1/')
  linker=$(ld --version | sed -n '1s/.* 2\.\([0-9]*\).*/\1/p')
  if [ "$rust_minor" -ge 101 ] && [ "${linker:-0}" -lt 44 ]; then
    echo "Rust 1.101 and newer do not work with the linker of this Rtools." >&2
    echo "Use Rust 1.100.1 for this package. In a terminal, run:" >&2
    echo "  rustup toolchain install 1.100.1 --target $1" >&2
    echo "Then in R, run this line and install the package again:" >&2
    echo '  Sys.setenv(RUSTUP_TOOLCHAIN = "1.100.1")' >&2
    exit 1
  fi
fi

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
