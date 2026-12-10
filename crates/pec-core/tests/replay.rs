#![cfg(all(feature = "std", target_os = "linux"))]

use ed25519_dalek::SigningKey;
use pec_core::preview::{Decision, Policy, Witness};
use pec_core::replay::{finalize_once, ReplayError};
use std::fs;

#[test]
fn challenge_is_durable_and_only_one_concurrent_call_succeeds() {
    let ledger = std::env::temp_dir().join(format!("pec-replay-{}", std::process::id()));
    fs::create_dir(&ledger).unwrap();
    let witnesses = [Witness {
        key: SigningKey::from_bytes(&[7; 32]).verifying_key(),
        domain: 1,
    }];
    let policy = Policy {
        context: [1; 32],
        challenge: [2; 32],
        opens_at: 1,
        expires_at: 10,
        witnesses: &witnesses,
        minimum_domains: 1,
        target_milli_celsius: 20_000,
        tolerance_milli_celsius: 100,
    };
    assert!(matches!(
        finalize_once(&ledger, &policy, 10, &[]),
        Err(ReplayError::Batch(_))
    ));
    let results = std::thread::scope(|scope| {
        let a = scope.spawn(|| finalize_once(&ledger, &policy, 5, &[]));
        let b = scope.spawn(|| finalize_once(&ledger, &policy, 5, &[]));
        [a.join().unwrap(), b.join().unwrap()]
    });
    assert_eq!(
        results
            .iter()
            .filter(|r| matches!(r, Ok(report) if report.decision == Decision::Unknown))
            .count(),
        1
    );
    assert_eq!(
        results
            .iter()
            .filter(|r| matches!(r, Err(ReplayError::AlreadyConsumed)))
            .count(),
        1
    );
    assert!(matches!(
        finalize_once(&ledger, &policy, 5, &[]),
        Err(ReplayError::AlreadyConsumed)
    ));
    fs::remove_dir_all(ledger).unwrap();
}
