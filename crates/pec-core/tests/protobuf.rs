#![cfg(feature = "proto")]

use pec_core::{
    proto::{FixedPointQ64, PhysicalClaim, PhysicalEvidenceObject},
    Q64,
};
use prost::Message;

#[test]
fn q64_preserves_signed_raw_words() {
    for value in [Q64::MIN, Q64::MAX, Q64::ZERO, Q64::ONE, Q64(-1), Q64(1)] {
        let message = FixedPointQ64::from(value);
        let decoded = FixedPointQ64::decode(&*message.encode_to_vec()).unwrap();
        assert_eq!(Q64::from(decoded), value);
    }
    let negative_fraction = FixedPointQ64::from(Q64(-1));
    assert_eq!(negative_fraction.high_integer, -1);
    assert_eq!(negative_fraction.low_fraction, u64::MAX);
}

#[test]
fn protobuf_transport_round_trips() {
    let claim = PhysicalClaim {
        claim_id: vec![0x42; 32],
        topic: "temperature.celsius".into(),
        asserted_quantity: Some(Q64::from_int(20).into()),
        ..PhysicalClaim::default()
    };
    let object = PhysicalEvidenceObject {
        evidence_id: vec![0x24; 32],
        timestamp_ns: 100,
        ..PhysicalEvidenceObject::default()
    };
    assert_eq!(
        PhysicalClaim::decode(&*claim.encode_to_vec()).unwrap(),
        claim
    );
    assert_eq!(
        PhysicalEvidenceObject::decode(&*object.encode_to_vec()).unwrap(),
        object
    );
}
