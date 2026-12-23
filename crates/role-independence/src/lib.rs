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

mod check;
mod error;
mod input;
mod report;
mod table;

use ix_trace_rs::implements;

pub use error::{Error, ErrorCode};
pub use input::{
    ApprovalMeaning, ApprovalNeed, ApprovalTrail, Basis, IndependencePolicy, Person, PolicyLevel,
    PolicySource, ProductRelease, ReleaseItem, ReleaseRoles, RequiredRole, RoleHolder,
    RoleSeparation, Separation, TrailEntry,
};
pub use report::{
    Approval, Finding, FindingCode, Holder, ItemReport, Outcome, Report, RuleResult, SignedApproval,
};

use check::ItemCheck;
use table::{Tables, key};

/// Compares the roles of a release with a policy.
///
/// A trail that no role names is not read further than its protocol and record id.
///
/// # Errors
///
/// When the policy, the record or the trails contradict themselves. The error names the
/// value, and its code the kind of cause.
#[implements("FR-503-AC-1", "FR-503-AC-8", "FR-503-AC-11")]
pub fn evaluate(
    policy: &IndependencePolicy,
    roles: &ReleaseRoles,
    trails: &[ApprovalTrail],
) -> Result<Report, Error> {
    let tables = Tables::read(policy, roles, trails)?;
    let items: Vec<_> = roles
        .items
        .iter()
        .map(|item| {
            let held: Vec<_> = roles
                .roles
                .iter()
                .filter(|holder| key(&holder.item) == key(&item.item))
                .collect();
            ItemCheck::run(&tables, policy, &item.item, &item.level, &held)
        })
        .collect();
    Ok(Report {
        release: roles.release.clone(),
        outcome: items
            .iter()
            .map(|item| item.outcome)
            .max()
            .unwrap_or(Outcome::Missing),
        basis: policy.basis.clone(),
        sources: policy.sources.clone(),
        items,
    })
}
