# Research backlog

The [public issue tracker](https://github.com/Chamath-Adithya/depin-mesh-protocol/issues)
showed three open issues on 10 December 2026.

| Issue | Reconciliation and local follow-through |
| --- | --- |
| [#1 Q64.64 saturation](https://github.com/Chamath-Adithya/depin-mesh-protocol/issues/1) | Implemented at the prior baseline. Tests cover both saturation directions for each operation. |
| [#2 Buf and Prost generation](https://github.com/Chamath-Adithya/depin-mesh-protocol/issues/2) | Implemented locally with pinned Buf/Prost generation, Prost and Serde types under the optional `proto` feature, and native round-trip tests. Independent protobuf round-trip and maintainer review remain open. |
| [#3 CORDIC formulations](https://github.com/Chamath-Adithya/depin-mesh-protocol/issues/3) | The RFC marks the circular rotation sketch and missing convergence, rounding and table requirements. Derive and cross-check exact finite-domain vectors before adopting a normative profile. |

The [research-preview profile](RESEARCH-PREVIEW.md) has a narrower implementation
and separate hardware and replication gates.
