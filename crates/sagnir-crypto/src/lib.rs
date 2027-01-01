#![no_std]
#![forbid(unsafe_code)]
#![deny(unused_must_use)]

use sagnir_core::{SagnirError, constant_time_bytes_choice};
use sanitization::{SecureSanitize, wipe};

// FIPS 204, Table 2. These public sizes constrain parsing, not authenticity.
pub const ML_DSA_44_SIGNATURE_BYTES: usize = 2_420;
pub const ML_DSA_65_SIGNATURE_BYTES: usize = 3_309;
pub const ML_DSA_87_SIGNATURE_BYTES: usize = 4_627;
pub const ML_DSA_SIGNATURE_BYTES_MIN: usize = ML_DSA_44_SIGNATURE_BYTES;
pub const ML_DSA_SIGNATURE_BYTES_MAX: usize = ML_DSA_87_SIGNATURE_BYTES;
pub const SIGNATURE_BYTES_MAX: usize = ML_DSA_SIGNATURE_BYTES_MAX;

/// Parameter tags only. A suite must also specify its revision, encoding,
/// mode and context. Live use separately requires provider and policy admission.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
#[repr(u16)]
pub enum SignatureAlgorithm {
    MlDsa44 = 4,
    MlDsa65 = 5,
    MlDsa87 = 6,
}

impl SignatureAlgorithm {
    #[must_use]
    pub const fn raw(self) -> u16 {
        self as u16
    }

    #[must_use]
    pub const fn signature_bytes(self) -> usize {
        match self {
            Self::MlDsa44 => ML_DSA_44_SIGNATURE_BYTES,
            Self::MlDsa65 => ML_DSA_65_SIGNATURE_BYTES,
            Self::MlDsa87 => ML_DSA_87_SIGNATURE_BYTES,
        }
    }
}

/// Tags 1 through 3 belonged to the pre-provider scaffold and must never
/// acquire new meanings. Never infer a parameter set from a byte length.
pub const fn parse_signature_algorithm(raw: u16) -> Result<SignatureAlgorithm, SagnirError> {
    match raw {
        4 => Ok(SignatureAlgorithm::MlDsa44),
        5 => Ok(SignatureAlgorithm::MlDsa65),
        6 => Ok(SignatureAlgorithm::MlDsa87),
        _ => Err(SagnirError::UnknownAlgorithm),
    }
}

#[must_use]
pub const fn max_signature_bytes_for(algorithm: SignatureAlgorithm) -> usize {
    algorithm.signature_bytes()
}

#[must_use]
pub const fn min_signature_bytes_for(algorithm: SignatureAlgorithm) -> usize {
    algorithm.signature_bytes()
}

#[must_use]
pub const fn valid_signature_len_for(algorithm: SignatureAlgorithm, len: usize) -> bool {
    len == algorithm.signature_bytes()
}

/// A length-checked, unverified byte string. Not evidence of signing authority.
#[derive(Clone, Eq)]
pub struct SignatureEnvelope<'a> {
    algorithm: SignatureAlgorithm,
    bytes: &'a [u8],
}

impl PartialEq for SignatureEnvelope<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.ct_eq(other)
    }
}

impl<'a> SignatureEnvelope<'a> {
    pub fn new(algorithm: SignatureAlgorithm, bytes: &'a [u8]) -> Result<Self, SagnirError> {
        if !valid_signature_len_for(algorithm, bytes.len()) {
            return Err(SagnirError::InvalidValue);
        }
        Ok(Self { algorithm, bytes })
    }

    #[must_use]
    pub const fn algorithm(&self) -> SignatureAlgorithm {
        self.algorithm
    }

    #[must_use]
    pub const fn len(&self) -> usize {
        self.bytes.len()
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }

    /// Compare bytes using subtle. Algorithm tags and lengths are public.
    #[must_use]
    pub fn ct_eq(&self, other: &Self) -> bool {
        let algorithm_eq = constant_time_bytes_choice(
            &self.algorithm.raw().to_le_bytes(),
            &other.algorithm.raw().to_le_bytes(),
        );
        let bytes_eq = constant_time_bytes_choice(self.bytes, other.bytes);

        (algorithm_eq & bytes_eq).into()
    }
}

impl core::fmt::Debug for SignatureEnvelope<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("SignatureEnvelope")
            .field("algorithm", &self.algorithm)
            .field(
                "bytes",
                &format_args!("[{} bytes redacted]", self.bytes.len()),
            )
            .finish()
    }
}

/// Inline buffer with 4,627 payload bytes. Prefer a borrowed envelope on
/// small stacks. Clearing this buffer cannot clear the caller's original.
pub struct OwnedSignature {
    algorithm: Option<SignatureAlgorithm>,
    bytes: [u8; SIGNATURE_BYTES_MAX],
}

const _: () = assert!(
    core::mem::size_of::<OwnedSignature>() <= 4_640,
    "OwnedSignature stack budget changed; update security controls before release"
);

impl OwnedSignature {
    pub fn new(algorithm: SignatureAlgorithm, bytes: &[u8]) -> Result<Self, SagnirError> {
        SignatureEnvelope::new(algorithm, bytes)?;
        let mut owned = Self {
            algorithm: Some(algorithm),
            bytes: [0; SIGNATURE_BYTES_MAX],
        };
        owned.bytes[..bytes.len()].copy_from_slice(bytes);
        Ok(owned)
    }

    /// Cleared storage has no algorithm and cannot be reinterpreted.
    #[must_use]
    pub const fn algorithm(&self) -> Option<SignatureAlgorithm> {
        self.algorithm
    }

    #[must_use]
    pub const fn len(&self) -> usize {
        match self.algorithm {
            Some(algorithm) => algorithm.signature_bytes(),
            None => 0,
        }
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.algorithm.is_none()
    }

    pub fn as_envelope(&self) -> Result<SignatureEnvelope<'_>, SagnirError> {
        let algorithm = self.algorithm.ok_or(SagnirError::InvalidValue)?;
        SignatureEnvelope::new(algorithm, &self.bytes[..self.len()])
    }
}

impl SecureSanitize for OwnedSignature {
    fn secure_sanitize(&mut self) {
        wipe::array(&mut self.bytes);
        self.algorithm = None;
    }
}

impl Drop for OwnedSignature {
    fn drop(&mut self) {
        self.secure_sanitize();
    }
}

impl core::fmt::Debug for OwnedSignature {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("OwnedSignature")
            .field("algorithm", &self.algorithm)
            .field("bytes", &format_args!("[{} bytes redacted]", self.len()))
            .finish()
    }
}

#[cfg(test)]
mod tests;
