# Research roadmap and evidence gates

The reference repository verifies Q64.64 addition and subtraction and protobuf schema lint. Firmware, relay and consensus claims require separate experimental evidence.

| Stage | Specification gap | Implementation gap | Verification exit |
| --- | --- | --- | --- |
| Canonical evidence | Freeze signed fields, encoding, domain separation, unknown field handling, size bounds and version rules | Add generated bindings and a bounded parser | Publish canonical positive and rejection vectors consumed by two implementations |
| Deterministic arithmetic | Set rounding, saturation, CORDIC tables, edge cases and evaluation order | Extend the no-std reference arithmetic | Bit-for-bit results across native and WASM plus a physical embedded target |
| Evidence lifecycle | Specify clock tolerance, monotonic counters, restart persistence, revocation and trust roots | Reference validator with explicit rejection reasons | Reproducible fixtures for stale, duplicate, malformed and revoked evidence |
| Network behavior | State quorum, fault model, delay, partition behavior and resource budgets | Bounded relay and durable replay state | Seeded simulation with published schedules, then observed recovery on separate machines |
| Physical evidence | Define sensor calibration, uncertainty, ground truth and limits of inference | Instrumented firmware and a recorded device profile | Compare against a calibrated reference instrument and report false acceptance and rejection rates |

Keep [issue #2](https://github.com/Chamath-Adithya/depin-mesh-protocol/issues/2) and [issue #3](https://github.com/Chamath-Adithya/depin-mesh-protocol/issues/3) scoped to bindings and deterministic math. Confirm issue #1 against the existing arithmetic before tracker cleanup. Verify the security reporting address and key fingerprint before inviting confidential disclosures.

Record commit, toolchain, experiment seed, hardware, and input digest with every result. Publish the experimental limitations with each research update. The first public invitation should request feedback on one evidence format or a contributed test vector.
