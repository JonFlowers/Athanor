#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
git --version
command -v rustup >/dev/null || { echo 'Athanor requires rustup in this environment.' >&2; exit 1; }
rustup toolchain install stable --profile minimal --component rustfmt --component clippy
rustc --version
cargo --version
cargo fmt --version
cargo clippy --version
if [[ -f Cargo.lock && -f Cargo.toml ]]; then
  cargo fetch --locked
fi
