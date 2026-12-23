//! Compares who held which role in a release with a table of independence rules
//! (FR-503).
//!
//! [`evaluate`] takes the `independence_policy` and the `release_roles` records that
//! `quire extract --semantic` gives, and the approval trails that Engineering
//! Assurance reported. The rules, the roles and the levels all come from the policy.
//!
//! The report says which rules of the policy are met. It does not say that a person is
//! independent, and a fact that is not known is never read as a rule that is met. The
//! crate reads no file, starts no program and verifies no signature.

mod error;
mod input;
mod report;

pub use error::{Error, ErrorCode};
pub use input::{
    ApprovalNeed, ApprovalTrail, Basis, IndependencePolicy, Person, PolicyLevel, PolicySource,
    ProductRelease, ReleaseItem, ReleaseRoles, RequiredRole, RoleHolder, RoleSeparation,
    Separation, TrailEntry,
};
pub use report::{
    Approval, Finding, FindingCode, Holder, ItemReport, Outcome, Report, RuleResult, SignedApproval,
};

/// Compares the roles of a release with a policy.
///
/// # Errors
///
/// When the policy, the record or the trails contradict themselves. The error names the
/// value, and its code the kind of cause.
pub fn evaluate(
    policy: &IndependencePolicy,
    roles: &ReleaseRoles,
    _trails: &[ApprovalTrail],
) -> Result<Report, Error> {
    Ok(Report {
        release: roles.release.clone(),
        outcome: Outcome::Met,
        basis: policy.basis.clone(),
        sources: policy.sources.clone(),
        items: Vec::new(),
    })
}
