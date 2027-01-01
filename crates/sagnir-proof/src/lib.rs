#![no_std]
#![forbid(unsafe_code)]
#![deny(unused_must_use)]

use sagnir_core::SagnirError;
use sagnir_policy::PolicyResult;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ProofStatus {
    /// Reserved for a future target-bound verifier. A status is not proof.
    Verified,
    MissingEvidence,
    Invalid,
}

/// A diagnostic, never an authorization capability. No live verifier exists.
/// Callers cannot manufacture a verified report or attach a policy allowance
/// to a failed check.
///
/// ```compile_fail
/// use sagnir_proof::{ProofReport, ProofStatus};
/// use sagnir_policy::PolicyResult;
/// let _ = ProofReport { status: ProofStatus::Verified, policy: PolicyResult::Allow };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ProofReport {
    status: ProofStatus,
    policy: PolicyResult,
}

impl ProofReport {
    pub const fn new(status: ProofStatus, policy: PolicyResult) -> Result<Self, SagnirError> {
        match (status, policy) {
            (
                ProofStatus::MissingEvidence | ProofStatus::Invalid,
                PolicyResult::Deny | PolicyResult::RequireProof | PolicyResult::Quarantine,
            ) => Ok(Self { status, policy }),
            _ => Err(SagnirError::InvalidValue),
        }
    }

    #[must_use]
    pub const fn status(self) -> ProofStatus {
        self.status
    }

    #[must_use]
    pub const fn policy(self) -> PolicyResult {
        self.policy
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proof_report_records_status() {
        let report = ProofReport::new(ProofStatus::MissingEvidence, PolicyResult::RequireProof);
        assert_eq!(
            report.map(|value| (value.status(), value.policy())),
            Ok((ProofStatus::MissingEvidence, PolicyResult::RequireProof))
        );
    }

    #[test]
    fn diagnostics_never_assert_success_or_policy_allowance() {
        for status in [
            ProofStatus::MissingEvidence,
            ProofStatus::Invalid,
            ProofStatus::Verified,
        ] {
            for policy in [
                PolicyResult::Allow,
                PolicyResult::Deny,
                PolicyResult::Quarantine,
                PolicyResult::RequireProof,
            ] {
                let report = ProofReport::new(status, policy);
                if status == ProofStatus::Verified || policy == PolicyResult::Allow {
                    assert_eq!(report, Err(SagnirError::InvalidValue));
                } else {
                    assert_eq!(
                        report.map(|r| (r.status(), r.policy())),
                        Ok((status, policy))
                    );
                }
            }
        }
    }
}
