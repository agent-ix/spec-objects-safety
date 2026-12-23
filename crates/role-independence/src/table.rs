//! The tables of the inputs, checked for contradictions and ready to look up.

use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::implements;
use unicode_normalization::UnicodeNormalization;

use crate::error::{Error, ErrorCode};
use crate::input::{ApprovalTrail, IndependencePolicy, Person, ReleaseRoles, RoleSeparation};

const TRAIL_PROTOCOL: &str = "engineering-assurance.approval-trail-result/v1";
/// What an author writes for a person who is not known.
const UNKNOWN: &str = "unknown";
/// What an author writes for a fact that is not known, by its letters and digits.
const NOT_KNOWN: [&str; 7] = [
    UNKNOWN,
    "none",
    "na",
    "tbd",
    "tbc",
    "notknown",
    "notapplicable",
];
/// What an author writes for no manager or no approval.
const NONE: &str = "none";

/// A value without its case, repeated spaces, Unicode composition and invisible
/// characters. Two values with one key are equal.
pub fn key(value: &str) -> String {
    let visible: String = value.nfkc().filter(|&it| !is_invisible(it)).collect();
    visible
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
        .nfkc()
        .collect()
}

/// The letters and digits of a value without accents, without the marks that writers leave out or
/// swap, and with common second spellings read as one. Any other vowel sign that is alphanumeric
/// counts as a letter. Two values with different keys and one such text are alike: nobody can
/// tell whether they mean the same.
#[implements("FR-503-AC-15")]
fn letters(value: &str) -> String {
    let mut letters = String::new();
    let kept = key(value)
        .nfkd()
        .filter(|&it| it.is_alphanumeric() && !is_left_out(it))
        .collect::<Vec<_>>();
    for it in kept {
        match it {
            'ø' => push_folded(&mut letters, 'o'),
            'ł' => push_folded(&mut letters, 'l'),
            'đ' | 'ð' => push_folded(&mut letters, 'd'),
            'ħ' => push_folded(&mut letters, 'h'),
            'ŧ' => push_folded(&mut letters, 't'),
            'ı' => push_folded(&mut letters, 'i'),
            'ß' => "ss".chars().for_each(|to| push_folded(&mut letters, to)),
            'æ' => "ae".chars().for_each(|to| push_folded(&mut letters, to)),
            'œ' => "oe".chars().for_each(|to| push_folded(&mut letters, to)),
            'þ' => "th".chars().for_each(|to| push_folded(&mut letters, to)),
            // Arabic alef maqsura and Farsi yeh, keheh, teh marbuta and heh goal.
            '\u{649}' | '\u{6cc}' => push_folded(&mut letters, '\u{64a}'),
            '\u{6a9}' => push_folded(&mut letters, '\u{643}'),
            '\u{629}' | '\u{6c1}' => push_folded(&mut letters, '\u{647}'),
            other => push_folded(&mut letters, other),
        }
    }
    letters
}

/// Adds a letter, and reads `ae`, `oe`, `ue` and `aa` as `a`, `o`, `u` and `a`.
fn push_folded(letters: &mut String, it: char) {
    let written_out = matches!(
        (letters.chars().next_back(), it),
        (Some('a' | 'o' | 'u'), 'e') | (Some('a'), 'a')
    );
    if !written_out {
        letters.push(it);
    }
}

/// Marks and signs that writers often leave out or swap: Hebrew points and accents, Arabic vowel
/// and hamza marks, the Devanagari nasal signs, the Arabic hamza and tatweel, and the modifier
/// apostrophes.
const fn is_left_out(it: char) -> bool {
    matches!(
        it,
        '\u{591}'..='\u{5c7}'
            | '\u{610}'..='\u{61a}'
            | '\u{64b}'..='\u{65f}'
            | '\u{670}'
            | '\u{6d6}'..='\u{6ed}'
            | '\u{901}'
            | '\u{902}'
            | '\u{621}'
            | '\u{640}'
            | '\u{2b9}'..='\u{2c1}'
    )
}

/// Characters that a reader cannot see and that are not spaces.
const fn is_invisible(it: char) -> bool {
    matches!(
        it,
        '\u{ad}'
            | '\u{34f}'
            | '\u{61c}'
            | '\u{180b}'..='\u{180f}'
            | '\u{200b}'..='\u{200f}'
            | '\u{202a}'..='\u{202e}'
            | '\u{2060}'..='\u{206f}'
            | '\u{fe00}'..='\u{fe0f}'
            | '\u{feff}'
            | '\u{e0000}'..='\u{e0fff}'
    )
}

/// How two known values compare.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Likeness {
    /// They have one key.
    Equal,
    /// They differ only in punctuation, spaces, accents or a common second spelling.
    Alike,
    /// They have different letters or digits.
    Different,
}

/// A fact that the record states.
#[derive(Clone, Debug)]
pub struct Fact {
    key: String,
    letters: String,
}

impl Fact {
    /// How this fact compares with another.
    #[implements("FR-503-AC-15")]
    pub fn compare(&self, other: &Self) -> Likeness {
        if self.key == other.key {
            Likeness::Equal
        } else if self.letters == other.letters {
            Likeness::Alike
        } else {
            Likeness::Different
        }
    }
}

/// The fact in a cell, or nothing if the cell says that it is not known.
#[implements("FR-503-AC-16")]
pub fn known(value: &str) -> Option<Fact> {
    let letters = letters(value);
    (!letters.is_empty() && !NOT_KNOWN.contains(&letters.as_str())).then(|| Fact {
        key: key(value),
        letters,
    })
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
    linked: BTreeMap<String, usize>,
    contradicted: Vec<Vec<&'a str>>,
    roles: BTreeSet<String>,
    meanings: BTreeSet<String>,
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
        if policy.approval_meanings.is_empty() {
            return Err(Error::new(
                ErrorCode::Empty,
                "the policy lists no approval meaning",
            ));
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
        let meanings = unique(
            "approval meaning",
            policy
                .approval_meanings
                .iter()
                .map(|it| (it.meaning.as_str(), ())),
        )?;
        let items = unique("item", roles.items.iter().map(|it| (it.item.as_str(), ())))?;
        let people = unique(
            "person",
            roles.people.iter().map(|it| (it.person.as_str(), it)),
        )?;
        let groups = linked(&roles.people);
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
            contradicted: contradicted(&groups, &people),
            linked: groups
                .iter()
                .enumerate()
                .flat_map(|(group, rows)| rows.iter().map(move |row| (key(&row.person), group)))
                .collect(),
            people,
            roles: named_roles(policy),
            meanings: meanings.into_keys().collect(),
            trails: read_trails(trails)?,
        })
    }

    /// The place of a level in the policy.
    pub fn rank(&self, level: &str) -> Option<usize> {
        self.levels.get(&key(level)).copied()
    }

    /// The row of a person. `unknown` names nobody, even in the People table.
    pub fn person(&self, name: &str) -> Option<&'a Person> {
        let name = key(name);
        self.people
            .get(&name)
            .copied()
            .filter(|_| known(&name).is_some())
    }

    /// Whether the rows of two people are linked, so that nobody can tell them apart.
    pub fn are_linked(&self, one: &str, other: &str) -> bool {
        let group = |name| self.linked.get(&key(name));
        group(one).is_some() && group(one) == group(other)
    }

    /// The known identities of the rows linked to the row of a person, that row included.
    #[implements("FR-503-AC-9")]
    pub fn linked_identities(&self, name: &str) -> Vec<Fact> {
        self.people
            .values()
            .filter(|other| self.are_linked(name, &other.person))
            .filter_map(|other| known(&other.identity))
            .collect()
    }

    /// The names of each group of linked rows that do not agree.
    pub fn contradicted(&self) -> &[Vec<&'a str>] {
        &self.contradicted
    }

    /// Whether the rows of a person do not agree.
    pub fn is_contradicted(&self, name: &str) -> bool {
        let name = key(name);
        let mut rows = self.contradicted.iter().flatten();
        rows.any(|row| key(row) == name)
    }

    /// Whether a row of the policy names the role, at any level.
    pub fn names_role(&self, role: &str) -> bool {
        self.roles.contains(&key(role))
    }

    /// Whether signed meanings state an approval and nothing else.
    pub fn approves(&self, meanings: &[String]) -> bool {
        !meanings.is_empty() && meanings.iter().all(|it| self.meanings.contains(&key(it)))
    }

    /// The trail of an approval record. Its id is compared as it is.
    pub fn trail(&self, record_id: &str) -> Option<&'a ApprovalTrail> {
        self.trails.get(record_id).copied()
    }
}

fn named_roles(policy: &IndependencePolicy) -> BTreeSet<String> {
    let required = policy.required_roles.iter().map(|row| &row.role);
    let separated = policy
        .separations
        .iter()
        .flat_map(|rule| [&rule.role, &rule.separate_from]);
    required.chain(separated).map(|role| key(role)).collect()
}

/// Rows that are linked, and the names and identities that link a further row to them.
#[derive(Default)]
struct Group {
    names: BTreeSet<String>,
    identities: BTreeSet<String>,
    rows: Vec<usize>,
}

/// Groups the rows whose names or identities are equal or alike, directly or through
/// other rows. The groups and their rows keep the order of the table.
#[implements("FR-503-AC-13", "FR-503-AC-15")]
fn linked(people: &[Person]) -> Vec<Vec<&Person>> {
    let mut groups: Vec<Group> = Vec::new();
    for (index, row) in people.iter().enumerate() {
        // `unknown` and the like name nobody, so two such rows are not one person.
        let name = known(&row.person).map(|fact| fact.letters);
        let identity = known(&row.identity).map(|fact| fact.letters);
        let (near, mut others): (Vec<_>, Vec<_>) = groups.into_iter().partition(|group| {
            name.as_ref().is_some_and(|it| group.names.contains(it))
                || identity
                    .as_ref()
                    .is_some_and(|it| group.identities.contains(it))
        });
        let mut group = Group::default();
        for it in near {
            group.names.extend(it.names);
            group.identities.extend(it.identities);
            group.rows.extend(it.rows);
        }
        group.names.extend(name);
        group.identities.extend(identity);
        group.rows.push(index);
        others.push(group);
        groups = others;
    }
    let mut rows: Vec<Vec<usize>> = groups.into_iter().map(|group| group.rows).collect();
    rows.iter_mut().for_each(|group| group.sort_unstable());
    rows.sort_unstable();
    rows.iter()
        .map(|group| {
            group
                .iter()
                .filter_map(|&index| people.get(index))
                .collect()
        })
        .collect()
}

/// Keeps the groups whose rows state different facts.
#[implements("FR-503-AC-13")]
fn contradicted<'a>(
    groups: &[Vec<&'a Person>],
    people: &BTreeMap<String, &'a Person>,
) -> Vec<Vec<&'a str>> {
    let letters_of = |value: &str| known(value).map(|fact| fact.letters);
    // A manager under two names with one identity is one manager.
    let manager = |row: &Person| {
        let listed = people.get(&key(&row.reports_to));
        listed
            .and_then(|it| letters_of(&it.identity))
            .unwrap_or_else(|| key(&row.reports_to))
    };
    groups
        .iter()
        .filter(|group| {
            let facts: BTreeSet<_> = group
                .iter()
                .map(|row| {
                    (
                        letters_of(&row.organisation),
                        letters_of(&row.unit),
                        manager(row),
                    )
                })
                .collect();
            facts.len() > 1
        })
        .map(|group| group.iter().map(|row| row.person.as_str()).collect())
        .collect()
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
