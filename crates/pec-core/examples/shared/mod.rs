use std::fmt::Write;

use ed25519_dalek::{Signer, SigningKey};
use pec_core::preview::{appraise, Observation, Policy, Witness, FRAME_LEN};

pub(super) fn sign(
    key: &SigningKey,
    temperature: i64,
    context: [u8; 32],
    challenge: [u8; 32],
) -> [u8; FRAME_LEN] {
    let mut observation = Observation {
        context,
        challenge,
        witness: key.verifying_key().to_bytes(),
        milli_celsius: temperature,
        signature: [0; 64],
    };
    observation.signature = key.sign(&observation.signing_bytes()).to_bytes();
    observation.encode()
}

pub fn simulate() -> String {
    // Public fixture keys and challenge. Never use these values on a live device.
    let keys = [1, 2, 3, 4].map(|seed| SigningKey::from_bytes(&[seed; 32]));
    let context = [0x23; 32];
    let challenge = [0x45; 32];
    let roster = [
        Witness {
            key: keys[0].verifying_key(),
            domain: 1,
        },
        Witness {
            key: keys[1].verifying_key(),
            domain: 2,
        },
        Witness {
            key: keys[2].verifying_key(),
            domain: 1,
        },
    ];
    let policy = Policy {
        context,
        challenge,
        opens_at: 10,
        expires_at: 20,
        witnesses: &roster,
        minimum_domains: 2,
        target_milli_celsius: 20_000,
        tolerance_milli_celsius: 500,
    };
    let submit =
        |witness: usize, temperature| sign(&keys[witness], temperature, context, challenge);
    let a = submit(0, 19_500);
    let b = submit(1, 20_500);
    let c = submit(2, 20_000);
    let low = submit(0, 19_499);
    let high = submit(1, 20_501);
    let unknown = submit(3, 20_000);
    let mut changed = b;
    changed[116] ^= 1;
    let mut broken_tag = b;
    broken_tag[0] ^= 1;
    let stale = sign(&keys[1], 20_000, context, [0; 32]);
    let other_context = sign(&keys[1], 20_000, [0; 32], challenge);

    let cases: &[(&str, &str, u64, &[[u8; FRAME_LEN]])] = &[
        ("honest-boundaries", "yes", 10, &[a, b]),
        ("reordered", "yes", 10, &[b, a]),
        ("all-missing", "yes", 10, &[]),
        ("one-dropped", "yes", 10, &[a]),
        ("duplicate-only", "yes", 10, &[a, a]),
        ("known-common-domain", "yes", 10, &[a, c]),
        ("unregistered-signer", "yes", 10, &[a, unknown]),
        ("modified-reading", "yes", 10, &[a, changed]),
        ("invalid-frame-tag", "yes", 10, &[a, broken_tag]),
        ("previous-challenge", "yes", 10, &[a, stale]),
        ("different-context", "yes", 10, &[a, other_context]),
        ("opposing-witness", "yes", 10, &[a, high]),
        (
            "equivocation-same-side",
            "yes",
            10,
            &[a, b, submit(0, 20_000)],
        ),
        ("honest-outside-tolerance", "no", 10, &[low, high]),
        ("coherent-false-readings", "no", 10, &[a, b]),
        ("early-batch", "yes", 9, &[a, b]),
        ("expired-batch", "yes", 20, &[a, b]),
        ("oversized-batch", "yes", 10, &[a; 65]),
    ];

    let mut csv = String::from("case,synthetic_truth,decision,supporting_domains,contradicting_domains,authenticated,rejected,equivocations\n");
    for (name, truth, tick, frames) in cases {
        match appraise(&policy, *tick, frames) {
            Ok(r) => writeln!(
                csv,
                "{name},{truth},{:?},{},{},{},{},{}",
                r.decision,
                r.supporting_domains,
                r.contradicting_domains,
                r.authenticated,
                r.rejected,
                r.equivocating_witnesses,
            )
            .unwrap(),
            Err(error) => writeln!(csv, "{name},{truth},{error:?},,,,,").unwrap(),
        }
    }
    csv
}
