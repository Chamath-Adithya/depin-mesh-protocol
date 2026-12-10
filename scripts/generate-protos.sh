#!/usr/bin/env bash
set -euo pipefail

case "${1:-}" in
  ''|--check) ;;
  *) echo "Usage: $0 [--check]" >&2; exit 2 ;;
esac

cd "$(dirname "${BASH_SOURCE[0]}")/.."
staging="$(mktemp -d)"
trap 'rm -rf "$staging"' EXIT
buf generate spec/proto --template spec/proto/buf.gen.yaml --output "$staging"
generated=depinmesh.pec.v1.rs
rustfmt --edition 2021 "$staging/$generated"
destination="crates/pec-core/src/proto/generated/$generated"
if [[ "${1:-}" == --check ]]; then
  diff -u "$destination" "$staging/$generated"
else
  cp "$staging/$generated" "$destination"
fi
