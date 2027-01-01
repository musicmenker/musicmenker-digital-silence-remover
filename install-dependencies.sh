#!/usr/bin/env bash
set -euo pipefail
command -v cargo >/dev/null || { echo 'Install Rust stable: https://rustup.rs' >&2; exit 1; }
cargo about --version >/dev/null 2>&1 || cargo install --locked cargo-about --features cli
cargo deb --version >/dev/null 2>&1 || cargo install --locked cargo-deb
cargo about --version
cargo deb --version

cargo audit --version >/dev/null 2>&1 || cargo install --locked cargo-audit
cargo audit --version
