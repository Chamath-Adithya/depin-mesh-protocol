//! Draft protobuf transport types. Signatures use the separate preview frame.

include!("generated/depinmesh.pec.v1.rs");

impl From<crate::Q64> for FixedPointQ64 {
    fn from(value: crate::Q64) -> Self {
        let raw = value.to_raw();
        Self {
            low_fraction: raw as u64,
            high_integer: (raw >> 64) as i64,
        }
    }
}

impl From<FixedPointQ64> for crate::Q64 {
    fn from(words: FixedPointQ64) -> Self {
        Self((i128::from(words.high_integer) << 64) | i128::from(words.low_fraction))
    }
}
