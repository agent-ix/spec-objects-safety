//! What the report states.

use serde::Serialize;

use crate::input::{Basis, PolicySource, ProductRelease, Separation};

/// The result of a rule, of an item or of a release.
///
/// The order is that of [`Ord::max`]: a rule that is not met outweighs a missing fact.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    /// The facts show that each rule is met.
    Met,
    /// A fact that a rule needs is not known.
    Missing,
    /// The facts show that a rule is not met.
    NotMet,
}

/// Which rules of a policy the roles of a release meet.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Report {
    /// The release.
    pub release: ProductRelease,
    /// The result of the release.
    pub outcome: Outcome,
    /// Where the rules come from.
    pub basis: Basis,
    /// Where each rule can be read.
    pub sources: Vec<PolicySource>,
    /// The result of each item, in the order of the record.
    pub items: Vec<ItemReport>,
}

/// Which rules the roles of one item meet.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ItemReport {
    /// The item.
    pub item: String,
    /// The level that the project assigned.
    pub level: String,
    /// The result of the item.
    pub outcome: Outcome,
    /// Who held which role.
    pub holders: Vec<Holder>,
    /// Each rule that applies to the item.
    pub rules: Vec<RuleResult>,
    /// Each rule that is not met and each fact that is missing.
    pub findings: Vec<Finding>,
}

/// One holder of a role.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Holder {
    /// The role.
    pub role: String,
    /// The name of the person, as the record gives it.
    pub person: String,
    /// The organisation. Absent for a person who is not listed.
    pub organisation: Option<String>,
    /// The unit. Absent for a person who is not listed.
    pub unit: Option<String>,
    /// The approval that the role names.
    pub approval: Option<Approval>,
}

/// An approval record and what its trail says about one person.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Approval {
    /// The id of the approved record.
    pub record_id: String,
    /// The digest of the approved record. Absent without a trail.
    pub record_digest: Option<String>,
    /// The verified approvals by this person, in the order of the trail.
    pub signed: Vec<SignedApproval>,
}

/// One verified approval.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SignedApproval {
    /// The signed tag.
    pub tag: Option<String>,
    /// When the person claims to have signed.
    pub claimed_at: Option<String>,
    /// What the person stated.
    pub meaning: Vec<String>,
}

/// The result of one rule for one item.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RuleResult {
    /// The role that must be separate.
    pub role: String,
    /// The role that it must be separate from.
    pub separate_from: String,
    /// How the two roles must be separate.
    pub separation: Separation,
    /// The names of the sources of the rule.
    pub sources: Vec<String>,
    /// The result.
    pub outcome: Outcome,
}

/// A rule that is not met or a fact that is missing.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Finding {
    /// What was found.
    pub code: FindingCode,
    /// The item.
    pub item: String,
    /// The roles that it is about.
    pub roles: Vec<String>,
    /// The people that it is about.
    pub people: Vec<String>,
    /// One sentence for a reader.
    pub message: String,
}

/// What a finding is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum FindingCode {
    /// One person holds both roles.
    SamePerson,
    /// The holder of the first role reports to the holder of the second.
    ReportsToOtherRole,
    /// Both holders belong to one unit.
    SameOrganisationalUnit,
    /// The policy does not list the level.
    LevelWithoutRules,
    /// A role has no holder.
    RoleMissing,
    /// No row of the policy names the role of a holder.
    RoleWithoutRules,
    /// The holder is unknown or is not listed.
    PersonUnknown,
    /// The identity of a person is not known.
    IdentityUnknown,
    /// Rows of one identity give different organisations, units or managers.
    PersonContradicted,
    /// Two identities, organisations or units differ only in spelling.
    SpellingUnclear,
    /// The organisation or the unit of a person is not known.
    OrganisationUnknown,
    /// The managers of a person are not known up to the last.
    ReportingLineUnknown,
    /// The policy requires an approval and the role names none.
    ApprovalMissing,
    /// No trail was supplied for the approval.
    ApprovalTrailMissing,
    /// The producer reports the trail as not complete.
    ApprovalTrailIncomplete,
    /// The trail has no verified approval by the holder.
    ApprovalNotVerified,
    /// The latest verified entry of the holder does not state an approval.
    ApprovalNotStanding,
}

impl FindingCode {
    /// The result that a finding of this kind gives its item.
    #[must_use]
    pub const fn outcome(self) -> Outcome {
        match self {
            Self::SamePerson | Self::ReportsToOtherRole | Self::SameOrganisationalUnit => {
                Outcome::NotMet
            }
            Self::LevelWithoutRules
            | Self::RoleMissing
            | Self::RoleWithoutRules
            | Self::PersonUnknown
            | Self::PersonContradicted
            | Self::SpellingUnclear
            | Self::IdentityUnknown
            | Self::OrganisationUnknown
            | Self::ReportingLineUnknown
            | Self::ApprovalMissing
            | Self::ApprovalTrailMissing
            | Self::ApprovalTrailIncomplete
            | Self::ApprovalNotVerified
            | Self::ApprovalNotStanding => Outcome::Missing,
        }
    }
}
