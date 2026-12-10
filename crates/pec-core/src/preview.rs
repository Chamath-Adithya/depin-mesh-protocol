//! Single-batch appraisal for a pinned physical-observation policy.

use ed25519_dalek::{Signature, VerifyingKey};

pub const MAX_WITNESSES: usize = 16;
pub const MAX_FRAMES: usize = 64;
const DOMAIN: &[u8; 13] = b"PEC-PREVIEW1\0";
pub const SIGNED_LEN: usize = 13 + 32 + 32 + 32 + 8;
pub const FRAME_LEN: usize = SIGNED_LEN + 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Observation {
    pub context: [u8; 32],
    pub challenge: [u8; 32],
    pub witness: [u8; 32],
    pub milli_celsius: i64,
    pub signature: [u8; 64],
}

impl Observation {
    pub fn signing_bytes(&self) -> [u8; SIGNED_LEN] {
        let mut bytes = [0; SIGNED_LEN];
        bytes[..13].copy_from_slice(DOMAIN);
        bytes[13..45].copy_from_slice(&self.context);
        bytes[45..77].copy_from_slice(&self.challenge);
        bytes[77..109].copy_from_slice(&self.witness);
        bytes[109..].copy_from_slice(&self.milli_celsius.to_be_bytes());
        bytes
    }

    pub fn encode(&self) -> [u8; FRAME_LEN] {
        let mut bytes = [0; FRAME_LEN];
        bytes[..SIGNED_LEN].copy_from_slice(&self.signing_bytes());
        bytes[SIGNED_LEN..].copy_from_slice(&self.signature);
        bytes
    }

    pub fn decode(bytes: &[u8; FRAME_LEN]) -> Option<Self> {
        if &bytes[..13] != DOMAIN {
            return None;
        }
        Some(Self {
            context: bytes[13..45].try_into().ok()?,
            challenge: bytes[45..77].try_into().ok()?,
            witness: bytes[77..109].try_into().ok()?,
            milli_celsius: i64::from_be_bytes(bytes[109..117].try_into().ok()?),
            signature: bytes[SIGNED_LEN..].try_into().ok()?,
        })
    }
}

#[derive(Clone, Copy)]
pub struct Witness {
    pub key: VerifyingKey,
    /// Administrator-assigned common failure domain. Different IDs do not establish independence.
    pub domain: u16,
}

pub struct Policy<'a> {
    pub context: [u8; 32],
    pub challenge: [u8; 32],
    pub opens_at: u64,
    pub expires_at: u64,
    pub witnesses: &'a [Witness],
    pub minimum_domains: usize,
    pub target_milli_celsius: i64,
    pub tolerance_milli_celsius: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Valid,
    Invalid,
    Unknown,
    Contested,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BatchError {
    InvalidPolicy,
    OutsideWindow,
    TooManyFrames,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Report {
    pub decision: Decision,
    pub supporting_domains: usize,
    pub contradicting_domains: usize,
    pub authenticated: usize,
    pub rejected: usize,
    pub equivocating_witnesses: usize,
}

#[derive(Clone, Copy, Default)]
struct WitnessVote {
    first_reading: Option<i64>,
    supports: bool,
    contradicts: bool,
    equivocates: bool,
}

/// Appraise one complete batch at the verifier's receipt tick.
/// The caller owns challenge generation, collection, and any durable replay state.
pub fn appraise(
    policy: &Policy<'_>,
    receipt_tick: u64,
    frames: &[[u8; FRAME_LEN]],
) -> Result<Report, BatchError> {
    if policy.opens_at >= policy.expires_at
        || policy.minimum_domains == 0
        || policy.witnesses.len() > MAX_WITNESSES
        || policy.witnesses.iter().enumerate().any(|(i, witness)| {
            witness.key.is_weak()
                || !witness.key.to_edwards().is_torsion_free()
                || witness.key.to_edwards().compress().as_bytes() != witness.key.as_bytes()
                || policy.witnesses[..i]
                    .iter()
                    .any(|prior| prior.key == witness.key)
        })
    {
        return Err(BatchError::InvalidPolicy);
    }
    let domain_count = policy
        .witnesses
        .iter()
        .enumerate()
        .filter(|(i, witness)| {
            !policy.witnesses[..*i]
                .iter()
                .any(|prior| prior.domain == witness.domain)
        })
        .count();
    if policy.minimum_domains > domain_count {
        return Err(BatchError::InvalidPolicy);
    }
    if !(policy.opens_at..policy.expires_at).contains(&receipt_tick) {
        return Err(BatchError::OutsideWindow);
    }
    if frames.len() > MAX_FRAMES {
        return Err(BatchError::TooManyFrames);
    }

    let mut votes = [WitnessVote::default(); MAX_WITNESSES];
    let mut authenticated = 0;
    for frame in frames {
        let Some(observation) = Observation::decode(frame) else {
            continue;
        };
        if observation.context != policy.context || observation.challenge != policy.challenge {
            continue;
        }
        let Some(index) = policy
            .witnesses
            .iter()
            .position(|w| w.key.as_bytes() == &observation.witness)
        else {
            continue;
        };
        let signature = Signature::from_bytes(&observation.signature);
        if policy.witnesses[index]
            .key
            .verify_strict(&frame[..SIGNED_LEN], &signature)
            .is_err()
        {
            continue;
        }
        authenticated += 1;
        let vote = &mut votes[index];
        let first = vote.first_reading.get_or_insert(observation.milli_celsius);
        vote.equivocates |= *first != observation.milli_celsius;
        let deviation = observation
            .milli_celsius
            .abs_diff(policy.target_milli_celsius);
        vote.supports |= deviation <= policy.tolerance_milli_celsius;
        vote.contradicts |= deviation > policy.tolerance_milli_celsius;
    }

    let count_domains = |select: fn(&WitnessVote) -> bool| {
        policy
            .witnesses
            .iter()
            .enumerate()
            .filter(|(index, witness)| {
                select(&votes[*index])
                    && !policy.witnesses[..*index]
                        .iter()
                        .zip(&votes)
                        .any(|(prior, vote)| prior.domain == witness.domain && select(vote))
            })
            .count()
    };
    let supporting_domains = count_domains(|vote| vote.supports);
    let contradicting_domains = count_domains(|vote| vote.contradicts);
    let equivocating_witnesses = votes.iter().filter(|vote| vote.equivocates).count();
    let decision =
        if equivocating_witnesses > 0 || (supporting_domains > 0 && contradicting_domains > 0) {
            Decision::Contested
        } else if supporting_domains >= policy.minimum_domains {
            Decision::Valid
        } else if contradicting_domains >= policy.minimum_domains {
            Decision::Invalid
        } else {
            Decision::Unknown
        };
    Ok(Report {
        decision,
        supporting_domains,
        contradicting_domains,
        authenticated,
        rejected: frames.len() - authenticated,
        equivocating_witnesses,
    })
}
