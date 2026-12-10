# Changelog

## 0.1.0-alpha (unreleased research preview)

- Adds a bounded Ed25519 verifier for signed sensor observations and a deterministic CSV demo with 18 synthetic cases across native Rust and WebAssembly.
- Includes optional generated Protobuf types and a Linux one-shot ledger that rejects repeated finalization on the same local filesystem. A failed write can consume a challenge.
- Verifies the crate from its extracted archive, including its dual license files, tests and byte-for-byte simulator output.

Two registered failure domains can report agreeing false readings and receive
`Valid`. The result describes the configured policy decision. Physical
measurement, independently verified failure domains, trusted challenge issuance,
cross-node replay coordination and distributed consensus remain research work.
