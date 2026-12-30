#!/usr/bin/env bash
set -euo pipefail

echo "==> Rust formatting"
cargo fmt --all -- --check
echo "==> Cargo check"
cargo check --all-targets

echo "==> Clippy"
cargo clippy --all-targets --all-features -- -D warnings

echo "==> Tests"
cargo test
echo "==> Validation terminée"
