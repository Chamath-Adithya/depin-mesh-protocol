//! Deterministic Q64.64 arithmetic and single-batch evidence appraisal.
//! See the repository's research-preview profile for the trust assumptions.

#![no_std]

#[cfg(feature = "std")]
extern crate std;

pub mod math;
pub mod preview;

#[cfg(feature = "proto")]
pub mod proto;

pub use math::q64::Q64;
