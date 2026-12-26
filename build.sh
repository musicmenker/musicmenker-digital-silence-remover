#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "$0")"
exec > >(tee build.log) 2>&1
cargo about --version && cargo deb --version || { echo 'Run ./install-dependencies.sh first.' >&2; exit 1; }
[[ -f Cargo.lock ]] || cargo generate-lockfile
cargo fmt --all
cargo check --locked
cargo clippy --locked --all-targets
cargo test --locked
cargo build --release --locked
mkdir -p target/debian
license_tmp=$(mktemp ./THIRD_PARTY_LICENSES.html.XXXXXX)
trap 'rm -f -- "$license_tmp"' EXIT
cargo about generate about.hbs > "$license_tmp"
[[ -s $license_tmp ]]
mv -- "$license_tmp" THIRD_PARTY_LICENSES.html
arch=$(dpkg --print-architecture)
deb="target/debian/mm-silence-trim_1.0.0-0_${arch}.deb"
cargo deb --no-build --output "$deb"
[[ $(dpkg-deb -f "$deb" Version) == 1.0.0-0 ]]
printf 'Package: %s\nInstall: sudo apt install %q\n' "$deb" "./$deb"
printf '\a'
