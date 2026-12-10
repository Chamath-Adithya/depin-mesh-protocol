//! A one-shot challenge ledger for a local Linux verifier.

use crate::preview::{appraise, BatchError, Policy, Report, FRAME_LEN};
use std::fmt::Write;
use std::fs::{File, OpenOptions};
use std::io;
use std::path::Path;

#[derive(Debug)]
pub enum ReplayError {
    Batch(BatchError),
    AlreadyConsumed,
    Storage(io::Error),
}

/// Finalize a complete batch once per context and challenge. The operator must
/// supply a private directory on a local filesystem that honors file creation
/// exclusivity and fsync. Keep the ledger across restarts. An interrupted
/// commit may consume the challenge without delivering a report.
pub fn finalize_once(
    ledger: &Path,
    policy: &Policy<'_>,
    receipt_tick: u64,
    frames: &[[u8; FRAME_LEN]],
) -> Result<Report, ReplayError> {
    let report = appraise(policy, receipt_tick, frames).map_err(ReplayError::Batch)?;
    let directory = File::open(ledger).map_err(ReplayError::Storage)?;
    let mut marker = std::string::String::with_capacity(128);
    for byte in policy.context.iter().chain(&policy.challenge) {
        write!(&mut marker, "{byte:02x}").expect("writing to String is infallible");
    }
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(ledger.join(marker))
        .map_err(|error| match error.kind() {
            io::ErrorKind::AlreadyExists => ReplayError::AlreadyConsumed,
            _ => ReplayError::Storage(error),
        })?;
    file.sync_all().map_err(ReplayError::Storage)?;
    directory.sync_all().map_err(ReplayError::Storage)?;
    Ok(report)
}
