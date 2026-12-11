#!/bin/sh
set -eu

cd "$(dirname "$0")/.."

cargo fmt --check
cargo clippy --workspace --all-targets
cargo test --workspace
cargo build --workspace

printf '\nVeyra Rust workspace checks passed.\n'
