#!/usr/bin/env bash
set -euo pipefail

root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
cd "$root"
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT

cargo package --locked -p pec-core --all-features --target-dir "$scratch/build"
shopt -s nullglob
archives=("$scratch/build"/package/pec-core-*.crate)
if (( ${#archives[@]} != 1 )); then
    echo "Expected exactly one pec-core archive" >&2
    exit 1
fi

mkdir "$scratch/unpacked"
tar -xzf "${archives[0]}" -C "$scratch/unpacked" --strip-components=1
cmp LICENSE-MIT "$scratch/unpacked/LICENSE-MIT"
cmp LICENSE-APACHE "$scratch/unpacked/LICENSE-APACHE"
cmp crates/pec-core/fixtures/simulation.csv "$scratch/unpacked/fixtures/simulation.csv"
manifest="$scratch/unpacked/Cargo.toml"
cargo test --locked --all-targets --all-features --manifest-path "$manifest"
cargo run --quiet --locked --manifest-path "$manifest" --example simulate > "$scratch/packaged.csv"
cmp crates/pec-core/fixtures/simulation.csv "$scratch/packaged.csv"
# Preserve the verified archive when the caller requests an output directory.
if (( $# == 1 )); then
    mkdir -p -- "$1"
    cp -- "${archives[0]}" "$1/"
fi
