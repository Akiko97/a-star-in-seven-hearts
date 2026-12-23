#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

# The generated glue and the Rust crate must use the same binding format.
version=$(awk '/^name = "wasm-bindgen"$/ { getline; gsub(/"/, "", $3); print $3; exit }' Cargo.lock)
if [[ "$(wasm-bindgen --version 2>/dev/null || true)" != "wasm-bindgen $version" ]]; then
    echo "Install the matching CLI with 'cargo install --locked --version $version wasm-bindgen-cli'." >&2
    exit 1
fi

# Keep absolute paths out of panic messages embedded in the public binary.
target="${CARGO_TARGET_DIR:-target}"
flags=(
    "--remap-path-prefix=$HOME=home"
    "--remap-path-prefix=$(rustc --print sysroot)=rust"
    "--remap-path-prefix=$(pwd -P)=starlight"
)
for registry in "${CARGO_HOME:-$HOME/.cargo}"/registry/src/*; do
    flags+=("--remap-path-prefix=$registry=crates")
done
(
    IFS=$'\x1f'
    export CARGO_ENCODED_RUSTFLAGS="${flags[*]}"
    cargo build --locked --release --lib --target wasm32-unknown-unknown --target-dir "$target"
)

stage=$(mktemp -d "$target/web.XXXXXXXX")
trap 'rm -rf "$stage"' EXIT
wasm-bindgen --target web --no-typescript --remove-name-section --remove-producers-section \
    --out-dir "$stage" --out-name starlight "$target/wasm32-unknown-unknown/release/starlight.wasm"
cp web/sky.js "$stage/"

# Relative imports keep the entry, generated bindings and WASM in one cache version.
bundle=$(
    cd "$stage"
    shasum -a 256 sky.js starlight.js starlight_bg.wasm | shasum -a 256 | cut -c1-20
)
mkdir -p "dist/assets/$bundle"
cp "$stage"/{sky.js,starlight.js,starlight_bg.wasm} "dist/assets/$bundle/"
cp web/favicon.png web/THIRD_PARTY_NOTICES.txt dist/
sed "s/__BUNDLE__/$bundle/g" web/index.html > dist/index.html
