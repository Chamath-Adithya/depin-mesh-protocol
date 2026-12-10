# DePIN-Mesh Protocol

DePIN-Mesh is an incomplete research preview for appraising signed sensor
observations. The current experiment asks whether a verifier can reach the same
decision on different runtimes when witnesses agree, disagree, or share a known
failure domain.

## Run the simulation

With Rust and Cargo (tested on Rust 1.90.0), run from the repository root:

```sh
cargo run --locked -p pec-core --example simulate
```

Use the [checked-in CSV](crates/pec-core/fixtures/simulation.csv) to inspect
the result without installing Rust. The
[packaged-crate check](scripts/verify-preview-package.sh) builds the crate
locally, then repeats the tests and demo from the extracted archive. The
[research preview candidate](CHANGELOG.md) is available from this checkout.

The simulator prints 18 synthetic cases as CSV. In `known-common-domain`, two
keys contribute one supporting vote. In `coherent-false-readings`, two groups
report readings within tolerance and the verifier returns `Valid` even though
the simulator labels the claim false. Here `Valid` means the configured appraisal
policy passed.

| Area | Research preview status |
| --- | --- |
| Rust | Saturating Q64.64 addition and subtraction and a bounded single-batch Ed25519 verifier |
| WebAssembly | The same simulation runs in Node via WebAssembly |
| Protobuf | Draft schemas and optional generated Rust bindings |
| ESP32 | Bench validation plan. Hardware measurements pending |
| Distributed consensus | Draft architecture. Hypergraph, relayer, attestation, and settlement remain research work |

- [Preview policy, frame format, threat model and claims](docs/RESEARCH-PREVIEW.md)
- [Reproduce the software evaluation](docs/EVALUATION.md)
- [Research preview changelog](CHANGELOG.md)
- [ESP32 bench plan](firmware/README.md)
- [RFC-0001 architecture and open hypotheses](spec/RFC-0001-PHYSICAL-EVIDENCE-CONSENSUS.md)
- [Contributing](docs/CONTRIBUTING.md), [governance](docs/GOVERNANCE.md), and [security reporting](docs/SECURITY.md)

Available under the [Apache License 2.0](LICENSE-APACHE) or the [MIT License](LICENSE-MIT).

See the [research verification roadmap](docs/RESEARCH_VERIFICATION.md) for interoperability and field experiment gates.
