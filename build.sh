#!/usr/bin/env bash
set -Eeuo pipefail
trap 'echo "ERROR: build failed at line $LINENO: $BASH_COMMAND" >&2' ERR
cd -- "$(dirname -- "$0")"
exec > >(tee build.log) 2>&1
cargo about --version && cargo deb --version || { echo 'Run ./install-dependencies.sh first.' >&2; exit 1; }
[[ -f Cargo.lock ]] || cargo generate-lockfile
cargo fmt --all
cargo check --locked
cargo clippy --locked --all-targets
cargo test --locked
cargo audit
cargo build --release --locked
mkdir -p target/debian
license_tmp=$(mktemp ./THIRD_PARTY_LICENSES.html.XXXXXX)
trap 'rm -f -- "$license_tmp"' EXIT
cargo about generate about.hbs > "$license_tmp"
[[ -s $license_tmp ]]
mv -- "$license_tmp" THIRD_PARTY_LICENSES.html
arch=$(dpkg --print-architecture)
deb="target/debian/mm-silence-trim_1.0.1-0_${arch}.deb"
cargo deb --no-build --output "$deb"
dpkg --compare-versions "$(dpkg-deb -f "$deb" Version)" eq 1.0.1-0 || { echo "ERROR: DEB version mismatch" >&2; exit 1; }
sha256sum "$deb" > SHA256SUMS
printf 'Package: %s\nInstall: sudo apt install %q\n' "$deb" "./$deb"
printf '\a'
