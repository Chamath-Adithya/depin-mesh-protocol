# Signed temperature observation preview

## Scope and inputs

One host appraises one batch against one configured temperature claim. It
accepts up to 64 fixed-size frames and up to 16 Ed25519 public keys. The trusted
policy pins a 32-byte context, a 32-byte challenge, a half-open receipt window
`[opens_at, expires_at)`, a positive domain threshold, a signed 64-bit target
temperature in millidegrees Celsius, an unsigned 64-bit inclusive tolerance,
and a mapping from registered keys to 16-bit failure-domain labels. The context
must identify the application, verifier scope, target resource and claim/policy
revision unambiguously within the caller's deployment. The library treats the
context as opaque. Challenge generation, context assignment, batch collection,
clock discipline and durable challenge consumption belong to the caller.

## Byte contract

All offsets are zero-based. Encoders emit exactly 181 bytes. Receivers must reject
other lengths before calling the fixed-array Rust interface.

| Offset | Size | Meaning |
| --- | --- | --- |
| 0 | 13 | ASCII `PEC-PREVIEW1` followed by one zero byte |
| 13 | 32 | Context |
| 45 | 32 | Challenge |
| 77 | 32 | Raw RFC 8032 Ed25519 public key encoding |
| 109 | 8 | Signed two's-complement temperature, most significant byte first |
| 117 | 64 | Ed25519 signature over bytes 0 through 116, with pure Ed25519 |

The verifier uses Dalek's strict verification, requires canonical roster key
encodings and rejects small-order and non-prime-subgroup roster keys. The
[OpenSSL vector](../crates/pec-core/fixtures/openssl-frame.txt) is a complete
hex-encoded frame from a public fixture key. This framing has its own version.
The draft protobuf fields, claims, digests, and attestation envelopes require a
separate interoperable profile before they can carry authenticated evidence.

## Appraisal

1. Reject a policy with a reversed or empty window, an invalid roster, a zero
   threshold or insufficient configured domains. Reject batches outside the
   receipt window or above the frame limit.
2. Ignore frames with a wrong tag, context, challenge, unregistered key or
   invalid signature. Count every authenticated frame in diagnostics, including
   repeats. A reading supports the claim if its exact unsigned absolute
   difference from the target is at most the tolerance. Other authenticated
   readings contradict the claim.
3. Count each domain once per side. Flag a witness that signed two distinct
   readings for this context and challenge, even on the same side. Either witness
   equivocation or votes on both sides returns `Contested`. Otherwise the
   threshold on the supporting side returns `Valid`, the threshold on the
   contradicting side returns `Invalid`, and the remaining cases return `Unknown`.

The report is local and carries neither an assurance tier nor settlement
finality. An opposing authenticated witness can force abstention, and an
over-cap batch fails as a whole. The per-call cap bounds verifier work while
leaving admission and repeated-call availability to the host.

## Threat model and falsifiable claims

The assets are the policy and challenge, witness keys, claimed reading and
decision, and the availability of appraisal. The trusted host controls the
roster, domain assignments, receipt tick, and batch membership. A transport
or collector can omit, duplicate, substitute or reorder frames. An enrolled
witness can sign arbitrary temperatures or equivocate. A shared supply, sensor
design, operator, calibration chain, or environment can correlate ostensibly
separate sources. Signing also establishes no sensor-to-key binding. The
simulator injects these assumptions at the observation level, with no network.

| Claim under its assumptions | Falsifier |
| --- | --- |
| Equal valid policies, receipt ticks and multisets of frames produce the same complete report, regardless of order. | A permutation changes any report field. |
| With pinned keys and Ed25519 integrity, an invalid signature or a wrong tag, context, nonce or key contributes zero votes. | An isolated rejected frame advances either domain count. |
| Repetition and adding keys in an already supporting domain alone cannot reach the support threshold within the batch cap. | Replays or additional keys entirely in one domain satisfy a threshold of two. A contradictory frame may still force contestation. |
| Assuming a distinct challenge for each batch and an honest receipt tick, a prior challenge contributes zero votes and an expired receipt is rejected. | A prior challenge counts in a different batch, or an expiry-boundary batch produces a report. Same-challenge full-batch resubmission remains possible with this stateless API. |
| A `Valid` result requires at least the configured number of supporting domains. For a false claim, if fewer domains can supply a supporting reading, false acceptance is impossible under that condition. | Fewer supporting domains yield `Valid`. The coherent-false simulation deliberately violates the physical assumption and returns `Valid`. |

The conditional support count gives no numerical physical error bound. A future
hardware hypothesis is that correctly classified common failure domains reduce
false acceptance in affected trials versus counting keys, at a possible cost
in coverage. Measure both outcomes on the same labelled windows. Credible
probability bounds require a defensible sampling distribution, uncertainty
budget, and evidence for domain assumptions.

## Primary sources and relation to the preview

- RFC 9334 separates attester evidence, verifier appraisal policy and relying
  party appraisal. Its nonce guidance informs challenge scope and state. This
  demo supplies software evidence and a local policy without certified
  endorsements or hardware attestation. [IETF RATS architecture, sections 3 and 10](https://www.rfc-editor.org/rfc/rfc9334.html)
- RFC 8032 specifies Ed25519 and publishes test vectors. The preview pins its own
  application frame on top of that signature primitive. [RFC 8032](https://www.rfc-editor.org/rfc/rfc8032.html)
- Protocol Buffers documents that deterministic serialization does not give
  canonical bytes across builds and implementations. The preview signs a
  fixed-length byte contract. [Protocol Buffers serialization guide](https://protobuf.dev/programming-guides/serialization-not-canonical/)
- Douceur's Sybil analysis motivates external enrollment assumptions. Labels
  controlled by one administrator express declared dependency, with independent
  operation left as an empirical question. [The Sybil Attack](https://www.microsoft.com/en-us/research/publication/the-sybil-attack/)
- Lamport, Shostak and Pease describe agreement among participants under
  explicit fault and communication assumptions. These batch experiments hold
  the input fixed and never exercise agreement on its membership. [The Byzantine Generals Problem](https://lamport.azurewebsites.net/pubs/byz.pdf)

On Linux, the optional local verifier entry point `pec_core::replay::finalize_once`
records each finalized context and challenge in a private persistent directory.
It records all decisions, including inconclusive reports. Call it only after
collecting the complete batch. Keep the ledger intact across restarts and
restrict write access to the verifier operator. The filesystem must honor
exclusive file creation and synchronization. A crash or storage error may consume
a challenge without returning a report. Recovery uses a newly issued challenge.
The ledger is local to one filesystem and grows by one file per finalized batch.
Challenge issuance, trusted time, backup rollback protection and cross-node
coordination remain operator or research work.
