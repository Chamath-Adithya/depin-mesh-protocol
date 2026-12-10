# Reproduce the research preview

From the repository root, with Cargo/Rust 1.90.0, Node 18 or later, Python 3
and OpenSSL 3, Buf 1.30.0, and the pinned Prost plugin:

```sh
rustup target add wasm32-unknown-unknown
cargo install --locked --version 0.4.0 protoc-gen-prost
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-targets --all-features
cargo test --locked --workspace --all-features --doc
cargo check --locked -p pec-core --no-default-features --features proto --target wasm32-unknown-unknown
cargo run --quiet --locked -p pec-core --example simulate > /tmp/pec-native.csv
cmp crates/pec-core/fixtures/simulation.csv /tmp/pec-native.csv
cargo build --locked --release -p pec-core --example wasm-sim --target wasm32-unknown-unknown
node scripts/check-wasm.mjs
python3 scripts/openssl-vector.py > /tmp/pec-openssl-frame.txt
cmp crates/pec-core/fixtures/openssl-frame.txt /tmp/pec-openssl-frame.txt
buf lint spec/proto
buf build spec/proto --as-file-descriptor-set -o /tmp/pec-draft.pb
scripts/generate-protos.sh --check
scripts/verify-preview-package.sh
```

The [case matrix](../crates/pec-core/fixtures/simulation.csv) is deterministic.
It exercises inclusive boundaries, permutation, missing data, duplicate votes,
known common domains, unregistered keys, altered bytes, wrong signatures through
payload mutation, wrong scope, expiration, equivocation, conflicting readings
and admission limits. The same signed batch returns `Valid` under both true
and false synthetic labels. Synthetic truth is an external scenario label,
intentionally invisible to the verifier.

The comparisons establish regression expectations for this implementation and
its Rust-to-WASM build. The OpenSSL script supplies an independent signing
implementation for one byte fixture. Independent verifier implementations,
independent replication, target-device testing and physical measurement are
pending. The matrix is a selected set of logical cases. Its row counts do not
estimate population error rates or throughput.

Before a hardware campaign, register the truth criteria, exclusions,
deployment assumptions, comparator, sampling units and acceptance thresholds.
Use the [ESP32 bench plan](../firmware/README.md) to collect and publish
per-window inputs, labels and decisions with sensitive identifiers removed.

To update generated code after changing a draft schema, run
`scripts/generate-protos.sh` and review the generated diff. The `proto`
feature adds the checked-in Prost and Serde types. Its native tests cover
claim and evidence encode/decode and signed Q64.64 word conversion. These are
same-implementation transport checks. Interoperability with a second
protobuf runtime remains open.

## Verify an archive before distribution

Run `scripts/verify-preview-package.sh /tmp/pec-preview` from a clean checkout
of the candidate commit. It runs Cargo's package verification, extracts the
archive into a temporary directory, checks the included license texts and case
matrix, and runs the packaged tests and simulator. It copies the verified crate
into the requested directory. Record its SHA-256 and the checkout revision for
the release record. Rebuild and verify again from the approved tag before any
distribution.
