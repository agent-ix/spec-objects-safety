//! The tables of the inputs, checked for contradictions and ready to look up.

use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::implements;

use crate::error::{Error, ErrorCode};
use crate::input::{ApprovalTrail, IndependencePolicy, Person, ReleaseRoles, RoleSeparation};

const TRAIL_PROTOCOL: &str = "engineering-assurance.approval-trail-result/v1";
/// What an author writes for a fact that is not known.
const UNKNOWN: &str = "unknown";
/// What an author writes for no manager or no approval.
const NONE: &str = "none";

/// A name without its case and repeated spaces, so that spelling makes no difference.
pub fn key(name: &str) -> String {
    name.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// The key of a value, or nothing for `unknown`.
pub fn known(value: &str) -> Option<String> {
    Some(key(value)).filter(|value| value != UNKNOWN && !value.is_empty())
}

/// Whether a cell says that there is nothing to name.
pub fn is_none(value: &str) -> bool {
    key(value) == NONE
}

/// The names of the sources in one cell.
pub fn sources(rule: &RoleSeparation) -> impl Iterator<Item = &str> {
    rule.sources.split(',').map(str::trim)
}

/// The inputs, looked up by [`key`].
pub struct Tables<'a> {
    levels: BTreeMap<String, usize>,
    people: BTreeMap<String, &'a Person>,
    trails: BTreeMap<&'a str, &'a ApprovalTrail>,
}

impl<'a> Tables<'a> {
    /// Reads the tables.
    ///
    /// # Errors
    ///
    /// When a table lists a value twice, or a row names a value that is not listed.
    #[implements("FR-503-AC-10")]
    pub fn read(
        policy: &'a IndependencePolicy,
        roles: &'a ReleaseRoles,
        trails: &'a [ApprovalTrail],
    ) -> Result<Self, Error> {
        if policy.levels.is_empty() {
            return Err(Error::new(ErrorCode::Empty, "the policy lists no level"));
        }
        if roles.items.is_empty() {
            return Err(Error::new(ErrorCode::Empty, "the record lists no item"));
        }
        let levels = unique(
            "level",
            policy
                .levels
                .iter()
                .enumerate()
                .map(|(rank, level)| (level.level.as_str(), rank)),
        )?;
        check_rules(policy, &levels)?;
        let items = unique("item", roles.items.iter().map(|it| (it.item.as_str(), ())))?;
        let people = unique(
            "person",
            roles.people.iter().map(|it| (it.person.as_str(), it)),
        )?;
        let mut held = BTreeSet::new();
        for row in &roles.roles {
            if !items.contains_key(&key(&row.item)) {
                return Err(Error::new(
                    ErrorCode::UnlistedItem,
                    format!(
                        "the role {} is for {}, which is not a listed item",
                        row.role, row.item
                    ),
                ));
            }
            if !held.insert((key(&row.item), key(&row.role), key(&row.person))) {
                return Err(Error::new(
                    ErrorCode::ListedTwice,
                    format!(
                        "{} is listed twice as {} of {}",
                        row.person, row.role, row.item
                    ),
                ));
            }
        }
        Ok(Self {
            levels,
            people,
            trails: read_trails(trails)?,
        })
    }

    /// The place of a level in the policy.
    pub fn rank(&self, level: &str) -> Option<usize> {
        self.levels.get(&key(level)).copied()
    }

    /// The row of a person.
    pub fn person(&self, name: &str) -> Option<&'a Person> {
        self.people.get(&key(name)).copied()
    }

    /// The trail of an approval record. Its id is compared as it is.
    pub fn trail(&self, record_id: &str) -> Option<&'a ApprovalTrail> {
        self.trails.get(record_id).copied()
    }
}

fn unique<'a, T>(
    what: &str,
    rows: impl Iterator<Item = (&'a str, T)>,
) -> Result<BTreeMap<String, T>, Error> {
    let mut found = BTreeMap::new();
    for (name, value) in rows {
        if found.insert(key(name), value).is_some() {
            return Err(Error::new(
                ErrorCode::ListedTwice,
                format!("the {what} {name} is listed twice"),
            ));
        }
    }
    Ok(found)
}

fn check_rules(policy: &IndependencePolicy, levels: &BTreeMap<String, usize>) -> Result<(), Error> {
    let listed = |level: &str, role: &str| {
        if levels.contains_key(&key(level)) {
            return Ok(());
        }
        Err(Error::new(
            ErrorCode::UnlistedLevel,
            format!("a row for {role} starts at {level}, which is not a listed level"),
        ))
    };
    let twice = |what: String| Error::new(ErrorCode::ListedTwice, what);
    let cited = unique(
        "source",
        policy.sources.iter().map(|it| (it.source.as_str(), ())),
    )?;
    let mut required = BTreeSet::new();
    for row in &policy.required_roles {
        listed(&row.from_level, &row.role)?;
        if !required.insert((key(&row.from_level), key(&row.role))) {
            return Err(twice(format!(
                "the role {} is required twice from {}",
                row.role, row.from_level
            )));
        }
    }
    let mut rules = BTreeSet::new();
    for rule in &policy.separations {
        let (role, other) = (&rule.role, &rule.separate_from);
        listed(&rule.from_level, role)?;
        if key(role) == key(other) {
            return Err(Error::new(
                ErrorCode::SameRole,
                format!("a rule separates {role} from itself"),
            ));
        }
        if let Some(source) = sources(rule).find(|name| !cited.contains_key(&key(name))) {
            return Err(Error::new(
                ErrorCode::UnlistedSource,
                format!(
                    "the rule for {role} and {other} cites {source}, which is not a listed source"
                ),
            ));
        }
        let kind = rule.separation as u8;
        if !rules.insert((key(&rule.from_level), key(role), key(other), kind)) {
            return Err(twice(format!(
                "the rule for {role} and {other} is listed twice from {}",
                rule.from_level
            )));
        }
    }
    Ok(())
}

fn read_trails(trails: &[ApprovalTrail]) -> Result<BTreeMap<&str, &ApprovalTrail>, Error> {
    let mut found = BTreeMap::new();
    for trail in trails {
        if trail.protocol != TRAIL_PROTOCOL {
            return Err(Error::new(
                ErrorCode::TrailProtocol,
                format!(
                    "the approval trail of {} has the protocol {}, not {TRAIL_PROTOCOL}",
                    trail.record_id, trail.protocol
                ),
            ));
        }
        if found.insert(trail.record_id.as_str(), trail).is_some() {
            return Err(Error::new(
                ErrorCode::RepeatedTrail,
                format!("two approval trails are for {}", trail.record_id),
            ));
        }
    }
    Ok(found)
}
