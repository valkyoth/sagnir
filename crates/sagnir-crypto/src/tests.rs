use super::*;
extern crate std;
use std::format;

// Independent values from FIPS 204 Table 2, not the implementation constants.
const PARAMETERS: [(u16, SignatureAlgorithm, usize); 3] = [
    (4, SignatureAlgorithm::MlDsa44, 2420),
    (5, SignatureAlgorithm::MlDsa65, 3309),
    (6, SignatureAlgorithm::MlDsa87, 4627),
];

#[test]
fn the_entire_tag_space_rejects_all_but_the_three_explicit_parameters() {
    for raw in 0..=u16::MAX {
        let expected = PARAMETERS
            .iter()
            .find(|(tag, _, _)| *tag == raw)
            .map(|&(_, algorithm, _)| algorithm)
            .ok_or(SagnirError::UnknownAlgorithm);
        assert_eq!(parse_signature_algorithm(raw), expected);
    }
    for (tag, algorithm, _) in PARAMETERS {
        assert_eq!(algorithm.raw(), tag);
    }
}

#[test]
fn owned_and_borrowed_envelopes_never_infer_a_parameter_from_length() {
    let bytes = [0x5a; 4692];
    for (_, algorithm, expected) in PARAMETERS {
        assert_eq!(min_signature_bytes_for(algorithm), expected);
        assert_eq!(max_signature_bytes_for(algorithm), expected);
        for len in 0..=bytes.len() {
            assert_eq!(valid_signature_len_for(algorithm, len), len == expected);
            assert_eq!(
                SignatureEnvelope::new(algorithm, &bytes[..len]).is_ok(),
                len == expected
            );
        }
        for len in [
            0,
            64,
            2420,
            3309,
            4627,
            2484,
            3373,
            4691,
            expected - 1,
            expected + 1,
        ] {
            assert_eq!(
                OwnedSignature::new(algorithm, &bytes[..len]).is_ok(),
                len == expected
            );
        }
        assert!(!valid_signature_len_for(algorithm, usize::MAX));
    }
}

#[test]
fn comparison_binds_algorithm_and_every_byte() -> Result<(), SagnirError> {
    let bytes = [17; SIGNATURE_BYTES_MAX];
    for (_, algorithm, len) in PARAMETERS {
        let envelope = SignatureEnvelope::new(algorithm, &bytes[..len])?;
        assert_eq!(envelope.algorithm(), algorithm);
        assert_eq!(envelope.len(), len);
        assert!(!envelope.is_empty());
        for (_, other, other_len) in PARAMETERS {
            let alternative = SignatureEnvelope::new(other, &bytes[..other_len])?;
            assert_eq!(envelope.ct_eq(&alternative), algorithm == other);
            assert_eq!(envelope == alternative, algorithm == other);
        }
        for index in [0, len / 2, len - 1] {
            let mut changed = bytes;
            changed[index] ^= 1;
            assert_ne!(
                envelope,
                SignatureEnvelope::new(algorithm, &changed[..len])?
            );
        }
    }
    Ok(())
}

#[test]
fn storage_is_redacted_and_clearing_does_not_leave_a_live_algorithm() -> Result<(), SagnirError> {
    for (_, algorithm, len) in PARAMETERS {
        let input = [219; SIGNATURE_BYTES_MAX];
        let mut owned = OwnedSignature::new(algorithm, &input[..len])?;
        let envelope = SignatureEnvelope::new(algorithm, &input[..len])?;
        assert_eq!(owned.as_envelope()?, envelope);
        assert_eq!(owned.algorithm(), Some(algorithm));
        assert_eq!(owned.len(), len);
        assert!(!owned.is_empty());
        for output in [format!("{owned:?}"), format!("{envelope:?}")] {
            assert!(output.contains("bytes redacted"));
            assert!(!output.contains("219"));
        }
        owned.bytes[len..].fill(42);
        for _ in 0..2 {
            owned.secure_sanitize();
            assert!(owned.bytes.iter().all(|&b| b == 0));
            assert_eq!(owned.algorithm(), None);
            assert_eq!(owned.len(), 0);
            assert!(owned.is_empty());
            assert_eq!(owned.as_envelope(), Err(SagnirError::InvalidValue));
        }
    }
    Ok(())
}
