//! What the report reads: the records of FR-501 and FR-502 as Quire extracts them,
//! and the members that it needs of an approval trail.

use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};

/// The record of an `independence_policy` (FR-502).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IndependencePolicy {
    /// Where the rules come from.
    pub basis: Basis,
    /// The levels, the least demanding first.
    pub levels: Vec<PolicyLevel>,
    /// The roles that must be recorded.
    pub required_roles: Vec<RequiredRole>,
    /// The signed meanings that count as an approval.
    pub approval_meanings: Vec<ApprovalMeaning>,
    /// The pairs of roles that must be separate.
    pub separations: Vec<RoleSeparation>,
    /// Where each rule can be read.
    pub sources: Vec<PolicySource>,
    #[serde(default, rename = "fields")]
    _fields: IgnoredAny,
    #[serde(default, rename = "evidence")]
    _evidence: IgnoredAny,
    #[serde(default, rename = "relations")]
    _relations: IgnoredAny,
    #[serde(default, rename = "clauses")]
    _clauses: IgnoredAny,
}

/// Where the rules of a policy come from, in one statement.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Basis {
    /// The statement.
    pub statement: String,
}

/// One level of a policy.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PolicyLevel {
    /// The name of the level.
    pub level: String,
}

/// A signed meaning that counts as an approval.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApprovalMeaning {
    /// What the signer states.
    pub meaning: String,
}

/// A role that must be recorded for each item from a level on.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RequiredRole {
    /// The first level at which the role is required.
    pub from_level: String,
    /// The role.
    pub role: String,
    /// Whether the holder must have signed an approval.
    pub approval: ApprovalNeed,
}

/// Whether a role needs a signed approval.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalNeed {
    /// The holder must have signed an approval.
    Required,
    /// The role needs no approval.
    NotRequired,
}

/// Two roles that must be separate from a level on.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoleSeparation {
    /// The first level at which the rule applies.
    pub from_level: String,
    /// The role that must be separate.
    pub role: String,
    /// The role that it must be separate from.
    pub separate_from: String,
    /// How the two roles must be separate.
    pub separation: Separation,
    /// The names of the sources, separated by commas.
    pub sources: String,
}

/// How two roles must be separate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Separation {
    /// Held by different people.
    Person,
    /// Also, the first holder does not report to the second.
    ReportingLine,
    /// Also, the holders belong to different organisations or units.
    OrganisationalUnit,
}

/// Where a rule can be read.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PolicySource {
    /// The name that the rules use.
    pub source: String,
    /// Who published it.
    pub publisher: String,
    /// The address.
    pub address: String,
    /// The day on which it was read.
    pub read_on: String,
}

/// The record of a `release_roles` document (FR-501).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReleaseRoles {
    /// The product and its release.
    pub release: ProductRelease,
    /// The items of the release.
    pub items: Vec<ReleaseItem>,
    /// The people who hold a role or manage somebody who does.
    pub people: Vec<Person>,
    /// Who held which role.
    pub roles: Vec<RoleHolder>,
    #[serde(default, rename = "fields")]
    _fields: IgnoredAny,
    #[serde(default, rename = "evidence")]
    _evidence: IgnoredAny,
    #[serde(default, rename = "relations")]
    _relations: IgnoredAny,
    #[serde(default, rename = "clauses")]
    _clauses: IgnoredAny,
}

/// A release of a product.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ProductRelease {
    /// The product.
    pub product: String,
    /// The release.
    pub release: String,
}

/// An item of a release and the level that the project assigned to it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReleaseItem {
    /// The item.
    pub item: String,
    /// The level.
    pub level: String,
}

/// A person. Any member but the name can be `unknown`.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Person {
    /// The name that the record uses.
    pub person: String,
    /// The name under which the person signs an approval.
    pub identity: String,
    /// The organisation.
    pub organisation: String,
    /// The unit of the organisation.
    pub unit: String,
    /// The name of the manager, or `none`.
    pub reports_to: String,
}

/// One holder of a role for an item.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoleHolder {
    /// The item.
    pub item: String,
    /// The role.
    pub role: String,
    /// The name of the person, or `unknown`.
    pub person: String,
    /// The id of the approval record that the person signed, or `none`.
    pub approval: String,
}

/// The members that the report needs of an
/// `engineering-assurance.approval-trail-result/v1`. The producer can add others.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct ApprovalTrail {
    /// The protocol of the document.
    pub protocol: String,
    /// The id of the approved record.
    pub record_id: String,
    /// The digest of the approved record.
    pub record_digest: String,
    /// Whether the producer could read every tag.
    pub complete: bool,
    /// The approvals and the other findings of the producer.
    pub entries: Vec<TrailEntry>,
}

/// One entry of an approval trail.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct TrailEntry {
    /// The verdict of the producer.
    pub status: String,
    /// The signed tag.
    #[serde(default)]
    pub tag: Option<String>,
    /// Who signed. Only an `approved` entry has it.
    #[serde(default)]
    pub approver: Option<String>,
    /// When the signer claims to have signed, in UTC. The width is fixed, so the order of
    /// the text is the order of time.
    #[serde(default)]
    pub claimed_at: Option<String>,
    /// What the signer stated.
    #[serde(default)]
    pub meaning: Vec<String>,
}
