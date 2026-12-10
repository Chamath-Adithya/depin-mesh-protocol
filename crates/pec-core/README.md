# pec-core

Rust research-preview library for signed Q64.64 saturating addition and
subtraction and single-batch appraisal of signed temperature observations.
The library supports `no_std`. The two simulator entry points use `std`.
The policy requires a trusted roster, challenge and receipt clock. The optional
`proto` feature provides draft Prost transport types and Serde derives.

Run `cargo run --locked -p pec-core --example simulate` to print the
synthetic case matrix. See the repository's research-preview profile for the
frame format, decision rules and evidence limits.

Licensed under Apache-2.0 OR MIT.
