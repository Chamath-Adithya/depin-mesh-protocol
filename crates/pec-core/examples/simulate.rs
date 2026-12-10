mod shared;

fn main() {
    print!("{}", shared::simulate());
}

#[cfg(test)]
mod tests {
    use super::shared::{sign, simulate};
    use ed25519_dalek::SigningKey;
    use pec_core::preview::{appraise, Observation, Policy, Witness};
    use pec_core::preview::{BatchError, Decision, FRAME_LEN};

    #[test]
    fn simulator_matches_reviewed_matrix() {
        assert_eq!(simulate(), include_str!("../fixtures/simulation.csv"));
    }

    #[test]
    fn limits_and_signed_bytes() {
        let key = SigningKey::from_bytes(&[1; 32]);
        let roster = [Witness {
            key: key.verifying_key(),
            domain: 7,
        }];
        let mut policy = Policy {
            context: [1; 32],
            challenge: [2; 32],
            opens_at: 0,
            expires_at: 2,
            witnesses: &roster,
            minimum_domains: 1,
            target_milli_celsius: i64::MIN,
            tolerance_milli_celsius: u64::MAX - 1,
        };
        let frame = sign(&key, i64::MAX, policy.context, policy.challenge);
        let observation = Observation::decode(&frame).unwrap();
        assert_eq!(&frame[..13], b"PEC-PREVIEW1\0");
        assert_eq!(&frame[13..45], &[1; 32]);
        assert_eq!(&frame[45..77], &[2; 32]);
        assert_eq!(&frame[77..109], key.verifying_key().as_bytes());
        assert_eq!(&frame[109..117], &i64::MAX.to_be_bytes());
        assert_eq!(frame, observation.encode());
        let expected = include_str!("../fixtures/openssl-frame.txt").trim();
        assert_eq!(expected.len(), FRAME_LEN * 2);
        for (index, byte) in frame.into_iter().enumerate() {
            assert_eq!(
                byte,
                u8::from_str_radix(&expected[index * 2..index * 2 + 2], 16).unwrap()
            );
        }
        assert_eq!(
            appraise(&policy, 1, &[frame]).unwrap().decision,
            Decision::Invalid
        );
        policy.tolerance_milli_celsius = u64::MAX;
        assert_eq!(
            appraise(&policy, 1, &[frame]).unwrap().decision,
            Decision::Valid
        );
        let duplicated_key = [
            roster[0],
            Witness {
                domain: 8,
                ..roster[0]
            },
        ];
        policy.witnesses = &duplicated_key;
        assert_eq!(
            appraise(&policy, 1, &[frame]),
            Err(BatchError::InvalidPolicy)
        );
        policy.witnesses = &roster;
        policy.minimum_domains = 2;
        assert_eq!(
            appraise(&policy, 1, &[frame]),
            Err(BatchError::InvalidPolicy)
        );
    }

    #[test]
    fn mixed_batch_is_order_independent() {
        let first = SigningKey::from_bytes(&[1; 32]);
        let second = SigningKey::from_bytes(&[2; 32]);
        let roster = [
            Witness {
                key: first.verifying_key(),
                domain: 1,
            },
            Witness {
                key: second.verifying_key(),
                domain: 2,
            },
        ];
        let policy = Policy {
            context: [1; 32],
            challenge: [2; 32],
            opens_at: 0,
            expires_at: 2,
            witnesses: &roster,
            minimum_domains: 2,
            target_milli_celsius: 0,
            tolerance_milli_celsius: 1,
        };
        let a = sign(&first, -1, policy.context, policy.challenge);
        let b = sign(&first, 1, policy.context, policy.challenge);
        let c = sign(&second, 2, policy.context, policy.challenge);
        let frames = [a, a, b, c];
        let expected = appraise(&policy, 1, &frames).unwrap();
        assert_eq!(expected.decision, Decision::Contested);
        assert_eq!(expected.equivocating_witnesses, 1);
        for i in 0..4 {
            for j in (0..4).filter(|&j| j != i) {
                for k in (0..4).filter(|&k| k != i && k != j) {
                    let l = 6 - i - j - k;
                    let permutation = [frames[i], frames[j], frames[k], frames[l]];
                    assert_eq!(appraise(&policy, 1, &permutation), Ok(expected));
                }
            }
        }
    }
}
