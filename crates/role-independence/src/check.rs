//! The checks of one item.

use std::collections::BTreeSet;

use ix_trace_rs::implements;

use crate::input::{
    ApprovalNeed, IndependencePolicy, Person, RequiredRole, RoleHolder, RoleSeparation, Separation,
};
use crate::report::{
    Approval, Finding, FindingCode, Holder, ItemReport, Outcome, RuleResult, SignedApproval,
};
use crate::table::{Fact, Likeness, Tables, is_none, key, known, sources};

/// The checks of one item and what they found so far.
pub struct ItemCheck<'a> {
    tables: &'a Tables<'a>,
    item: &'a str,
    findings: Vec<Finding>,
}

/// What the facts say about two holders under one rule.
enum Pair<'a> {
    Separate,
    /// The rule is broken: the finding and the people.
    Broken(FindingCode, Vec<&'a str>),
    /// These facts are not known: the finding and the people that it is about.
    Unclear(Vec<(FindingCode, Vec<&'a str>)>),
}

/// Whether two names are one person.
enum Same<'a> {
    Yes,
    No,
    /// The people whose identity would have to be known or spelt alike.
    Unclear(Vec<(FindingCode, Vec<&'a str>)>),
}

impl<'a> ItemCheck<'a> {
    /// Checks one item.
    pub fn run(
        tables: &'a Tables<'a>,
        policy: &'a IndependencePolicy,
        item: &'a str,
        level: &str,
        held: &[&'a RoleHolder],
    ) -> ItemReport {
        let mut check = Self {
            tables,
            item,
            findings: Vec::new(),
        };
        let rank = tables.rank(level);
        // Nothing applies at a level that the policy does not list.
        let applies = |from: &str| rank.is_some() && tables.rank(from) <= rank;
        if rank.is_none() {
            check.add(
                FindingCode::LevelWithoutRules,
                &[],
                &[],
                format!("The policy has no rules for the level {level} of {item}."),
            );
        }
        let rules: Vec<_> = policy
            .separations
            .iter()
            .filter(|rule| applies(&rule.from_level))
            .collect();
        let required: Vec<_> = policy
            .required_roles
            .iter()
            .filter(|row| applies(&row.from_level))
            .collect();
        let named = required.iter().map(|row| row.role.as_str()).chain(
            rules
                .iter()
                .flat_map(|rule| [rule.role.as_str(), rule.separate_from.as_str()]),
        );
        if rank.is_some() && rules.is_empty() && required.is_empty() {
            check.add(
                FindingCode::LevelWithoutRules,
                &[],
                &[],
                format!("No row of the policy applies at the level {level} of {item}."),
            );
        }
        check.contradicted_people(held);
        check.missing_roles(named, held);
        let holders = held
            .iter()
            .map(|holder| {
                let needs_approval = required.iter().any(|row| {
                    row.approval == ApprovalNeed::Required && key(&row.role) == key(&holder.role)
                });
                check.holder(holder, needs_approval)
            })
            .collect();
        let rules: Vec<_> = rules.iter().map(|rule| check.rule(rule, held)).collect();
        check.required_identities(&required, held);
        // A rule that is not met keeps the item from it, whatever the findings say.
        let of_rules = rules.iter().map(|rule| rule.outcome);
        let of_findings = check.findings.iter().map(|finding| finding.code.outcome());
        let outcome = of_rules.chain(of_findings).max().unwrap_or(Outcome::Met);
        ItemReport {
            item: item.to_owned(),
            level: level.to_owned(),
            outcome,
            holders,
            rules,
            findings: check.findings,
        }
    }

    fn add(&mut self, code: FindingCode, roles: &[&str], people: &[&str], message: String) {
        let owned = |names: &[&str]| names.iter().map(|&name| name.to_owned()).collect();
        self.findings.push(Finding {
            code,
            item: self.item.to_owned(),
            roles: owned(roles),
            people: owned(people),
            message,
        });
    }

    #[implements("FR-503-AC-6")]
    fn missing_roles(&mut self, named: impl Iterator<Item = &'a str>, held: &[&RoleHolder]) {
        let mut seen: BTreeSet<String> = held.iter().map(|holder| key(&holder.role)).collect();
        for role in named {
            if seen.insert(key(role)) {
                let message = format!("Nobody is recorded as {role} of {}.", self.item);
                self.add(FindingCode::RoleMissing, &[role], &[], message);
            }
        }
    }

    /// The policy requires the role, so somebody who can be told from others must hold it,
    /// also where no rule names it.
    #[implements("FR-503-AC-6")]
    fn required_identities(&mut self, required: &[&RequiredRole], held: &[&RoleHolder]) {
        let tables = self.tables;
        for holder in held {
            let role = key(&holder.role);
            if !required.iter().any(|row| key(&row.role) == role) {
                continue;
            }
            if let Some(person) = tables.person(&holder.person)
                && known(&person.identity).is_none()
            {
                self.unclear(FindingCode::IdentityUnknown, &holder.role, &person.person);
            }
        }
    }

    #[implements("FR-503-AC-13")]
    fn contradicted_people(&mut self, held: &[&RoleHolder]) {
        let tables = self.tables;
        for people in tables.contradicted() {
            let mut roles: Vec<&str> = Vec::new();
            for holder in held {
                let is_holder = people.iter().any(|it| key(it) == key(&holder.person));
                if is_holder && !roles.contains(&holder.role.as_str()) {
                    roles.push(&holder.role);
                }
            }
            let message = format!(
                "{} have names or identities that are equal or spelt alike, and different organisations, units or managers, so the rules for {} cannot rely on them.",
                people.join(" and "),
                self.item
            );
            self.add(FindingCode::PersonContradicted, &roles, people, message);
        }
    }

    /// One missing fact about one person, reported once for the item.
    fn unclear(&mut self, code: FindingCode, role: &str, person: &str) {
        let known_finding = self
            .findings
            .iter_mut()
            .find(|finding| finding.code == code && finding.people == [person]);
        if let Some(finding) = known_finding {
            if !finding.roles.iter().any(|it| it == role) {
                finding.roles.push(role.to_owned());
            }
            return;
        }
        let fact = match code {
            FindingCode::OrganisationUnknown => "The organisation or unit of",
            FindingCode::ReportingLineUnknown => "The manager of",
            _ => "The identity of",
        };
        let message = format!(
            "{fact} {person} is not known, so a rule for {} cannot be checked.",
            self.item
        );
        self.add(code, &[role], &[person], message);
    }

    #[implements("FR-503-AC-6", "FR-503-AC-9", "FR-503-AC-14")]
    fn holder(&mut self, held: &RoleHolder, needs_approval: bool) -> Holder {
        let (role, name) = (held.role.as_str(), held.person.as_str());
        let person = self.tables.person(name);
        if !self.tables.names_role(role) {
            let message = format!(
                "The policy has no rules for the role {role}, which {name} holds for {}.",
                self.item
            );
            self.add(FindingCode::RoleWithoutRules, &[role], &[name], message);
        }
        if person.is_none() {
            let message = if known(name).is_none() {
                format!("The {role} of {} is not known.", self.item)
            } else {
                format!(
                    "{name}, the {role} of {}, is not in the People table.",
                    self.item
                )
            };
            self.add(FindingCode::PersonUnknown, &[role], &[name], message);
        }
        let approval = if is_none(&held.approval) {
            if needs_approval {
                let message = format!(
                    "{name}, the {role} of {}, names no signed approval.",
                    self.item
                );
                self.add(FindingCode::ApprovalMissing, &[role], &[name], message);
            }
            None
        } else {
            Some(self.approval(held, person))
        };
        Holder {
            role: held.role.clone(),
            person: held.person.clone(),
            organisation: person.map(|it| it.organisation.clone()),
            unit: person.map(|it| it.unit.clone()),
            approval,
        }
    }

    #[implements("FR-503-AC-9")]
    fn approval(&mut self, held: &RoleHolder, person: Option<&'a Person>) -> Approval {
        let (role, name, record) = (
            held.role.as_str(),
            held.person.as_str(),
            held.approval.as_str(),
        );
        let Some(trail) = self.tables.trail(record) else {
            let message = format!(
                "No approval trail was supplied for {record}, which {name} names as {role} of {}.",
                self.item
            );
            self.add(FindingCode::ApprovalTrailMissing, &[role], &[name], message);
            return Approval {
                record_id: record.to_owned(),
                record_digest: None,
                signed: Vec::new(),
            };
        };
        if !trail.complete {
            let message = format!(
                "The approval trail of {record}, which {name} names as {role} of {}, is not complete.",
                self.item
            );
            self.add(
                FindingCode::ApprovalTrailIncomplete,
                &[role],
                &[name],
                message,
            );
        }
        let mut signed = Vec::new();
        if let Some(person) = person {
            if let Some(identity) = known(&person.identity) {
                let identity = &identity;
                let linked = self.tables.linked_identities(&person.person);
                // An approver who is not the holder and cannot be told apart from them.
                let is_near = |it: &Fact| match it.compare(identity) {
                    Likeness::Equal => false,
                    Likeness::Alike => true,
                    Likeness::Different => linked
                        .iter()
                        .any(|other| it.compare(other) != Likeness::Different),
                };
                let entries_by = |wanted: &dyn Fn(&Fact) -> bool| -> Vec<SignedApproval> {
                    let entries = trail.entries.iter().filter(|entry| {
                        let approver = entry.approver.as_deref().and_then(known);
                        entry.status == "approved" && approver.is_some_and(|it| wanted(&it))
                    });
                    entries
                        .map(|entry| SignedApproval {
                            tag: entry.tag.clone(),
                            claimed_at: entry.claimed_at.clone(),
                            meaning: entry.meaning.clone(),
                        })
                        .collect()
                };
                signed = entries_by(&|it| it.compare(identity) == Likeness::Equal);
                let mut with_near = signed.clone();
                with_near.extend(entries_by(&is_near));
                if signed.is_empty() {
                    let message = format!(
                        "The approval trail of {record} has no verified approval by {name}, the {role} of {}.",
                        self.item
                    );
                    self.add(FindingCode::ApprovalNotVerified, &[role], &[name], message);
                } else if !self.stands(&signed) {
                    let message = format!(
                        "The latest signed entry of {name}, the {role} of {}, for {record} does not state an approval that the policy lists.",
                        self.item
                    );
                    self.add(FindingCode::ApprovalNotStanding, &[role], &[name], message);
                } else if !self.stands(&with_near) {
                    let message = format!(
                        "The approval trail of {record} has an entry that states no approval and may be the latest, by an approver who cannot be told apart from {name}, the {role} of {}.",
                        self.item
                    );
                    self.add(FindingCode::SpellingUnclear, &[role], &[name], message);
                }
            } else {
                self.unclear(FindingCode::IdentityUnknown, role, &person.person);
            }
        }
        Approval {
            record_id: record.to_owned(),
            record_digest: Some(trail.record_digest.clone()),
            signed,
        }
    }

    /// Whether each entry that could be the latest states an approval.
    #[implements("FR-503-AC-9")]
    fn stands(&self, signed: &[SignedApproval]) -> bool {
        let latest = signed.iter().filter_map(|it| it.claimed_at.as_ref()).max();
        signed
            .iter()
            .filter(|it| it.claimed_at.is_none() || it.claimed_at.as_ref() == latest)
            .all(|it| self.tables.approves(&it.meaning))
    }

    #[implements("FR-503-AC-2", "FR-503-AC-12")]
    fn rule(&mut self, rule: &RoleSeparation, held: &[&'a RoleHolder]) -> RuleResult {
        let holders = |role: &str| {
            let role = key(role);
            held.iter()
                .filter(|holder| key(&holder.role) == role)
                .map(|holder| holder.person.as_str())
                .collect::<Vec<_>>()
        };
        let (first, second) = (holders(&rule.role), holders(&rule.separate_from));
        // A role without a holder has its own finding.
        let mut outcome = if first.is_empty() || second.is_empty() {
            Outcome::Missing
        } else {
            Outcome::Met
        };
        for &one in &first {
            for &other in &second {
                outcome = outcome.max(self.pair(rule, one, other));
            }
        }
        RuleResult {
            role: rule.role.clone(),
            separate_from: rule.separate_from.clone(),
            separation: rule.separation,
            sources: sources(rule).map(str::to_owned).collect(),
            outcome,
        }
    }

    fn pair(&mut self, rule: &RoleSeparation, one: &'a str, other: &'a str) -> Outcome {
        let (role, from) = (rule.role.as_str(), rule.separate_from.as_str());
        match self.compare(rule.separation, one, other) {
            Pair::Separate => Outcome::Met,
            Pair::Broken(code, people) => {
                let item = self.item;
                let message = match code {
                    FindingCode::ReportsToOtherRole => {
                        format!("{one}, the {role} of {item}, reports to {other}, the {from}.")
                    }
                    FindingCode::SameOrganisationalUnit => format!(
                        "{one}, the {role} of {item}, belongs to the same unit as {other}, the {from}."
                    ),
                    _ if people.len() > 1 => format!(
                        "{one}, the {role} of {item}, and {other}, the {from}, have one identity: they are one person."
                    ),
                    _ => format!("{one} is both the {role} and the {from} of {item}."),
                };
                self.add(code, &[role, from], &people, message);
                Outcome::NotMet
            }
            Pair::Unclear(facts) => {
                for (code, people) in facts {
                    if let [person] = people[..] {
                        let of_other = key(person) == key(other);
                        self.unclear(code, if of_other { from } else { role }, person);
                    } else {
                        let message = format!(
                            "{} cannot be told apart, because names, identities, organisations or units in their rows differ only in spelling, so the rule for the {role} and the {from} of {} cannot be checked.",
                            people.join(" and "),
                            self.item
                        );
                        self.add(code, &[role, from], &people, message);
                    }
                }
                Outcome::Missing
            }
        }
    }

    fn compare(&self, separation: Separation, one: &'a str, other: &'a str) -> Pair<'a> {
        match self.same(one, other) {
            Same::Yes if key(one) == key(other) => Pair::Broken(FindingCode::SamePerson, vec![one]),
            Same::Yes => Pair::Broken(FindingCode::SamePerson, vec![one, other]),
            Same::Unclear(facts) => Pair::Unclear(facts),
            Same::No => match separation {
                Separation::Person => Pair::Separate,
                Separation::ReportingLine => self.reporting_line(one, other),
                Separation::OrganisationalUnit => self.units(one, other),
            },
        }
    }

    #[implements("FR-503-AC-3", "FR-503-AC-7", "FR-503-AC-15")]
    fn same(&self, one: &'a str, other: &'a str) -> Same<'a> {
        // `unknown` in two roles is not one person.
        let is_stated = |name| known(name).is_some() || self.tables.person(name).is_some();
        if !is_stated(one) || !is_stated(other) {
            return Same::Unclear(Vec::new());
        }
        if key(one) == key(other) {
            return Same::Yes;
        }
        // A person who is not listed has a finding already.
        let (Some(one), Some(other)) = (self.tables.person(one), self.tables.person(other)) else {
            return Same::Unclear(Vec::new());
        };
        match (known(&one.identity), known(&other.identity)) {
            (Some(first), Some(second)) if first.compare(&second) == Likeness::Equal => Same::Yes,
            (Some(_), Some(_)) if self.tables.are_linked(&one.person, &other.person) => {
                Same::Unclear(vec![(
                    FindingCode::SpellingUnclear,
                    vec![one.person.as_str(), other.person.as_str()],
                )])
            }
            (Some(_), Some(_)) => Same::No,
            _ => Same::Unclear(
                [one, other]
                    .into_iter()
                    .filter(|person| known(&person.identity).is_none())
                    .map(|person| (FindingCode::IdentityUnknown, vec![person.person.as_str()]))
                    .collect(),
            ),
        }
    }

    /// Follows the managers of `one` until `other`, the last manager, or a gap.
    #[implements("FR-503-AC-4", "FR-503-AC-7", "FR-503-AC-13")]
    fn reporting_line(&self, one: &'a str, other: &'a str) -> Pair<'a> {
        let gap = |at: &'a str| Pair::Unclear(vec![(FindingCode::ReportingLineUnknown, vec![at])]);
        let mut met = BTreeSet::new();
        let mut at = one;
        let mut unclear = Vec::new();
        loop {
            let Some(person) = self.tables.person(at) else {
                return gap(at);
            };
            if self.tables.is_contradicted(at) {
                return Pair::Unclear(Vec::new());
            }
            met.insert(key(at));
            let manager = person.reports_to.as_str();
            if is_none(manager) {
                break;
            }
            match self.same(manager, other) {
                Same::Yes => {
                    return Pair::Broken(FindingCode::ReportsToOtherRole, vec![one, other]);
                }
                Same::No => {}
                Same::Unclear(facts) => unclear.extend(facts),
            }
            if self.tables.person(manager).is_none() || met.contains(&key(manager)) {
                return gap(at);
            }
            at = manager;
        }
        if unclear.is_empty() {
            Pair::Separate
        } else {
            Pair::Unclear(unclear)
        }
    }

    #[implements("FR-503-AC-5", "FR-503-AC-7", "FR-503-AC-13", "FR-503-AC-15")]
    fn units(&self, one: &'a str, other: &'a str) -> Pair<'a> {
        let (Some(first), Some(second)) = (self.tables.person(one), self.tables.person(other))
        else {
            return Pair::Unclear(Vec::new());
        };
        // The contradiction has a finding already.
        if self.tables.is_contradicted(one) || self.tables.is_contradicted(other) {
            return Pair::Unclear(Vec::new());
        }
        let compare =
            |value: fn(&Person) -> &str| Some(known(value(first))?.compare(&known(value(second))?));
        let without = |value: fn(&Person) -> &str| {
            [first, second]
                .into_iter()
                .filter(|&person| known(value(person)).is_none())
                .map(|person| {
                    (
                        FindingCode::OrganisationUnknown,
                        vec![person.person.as_str()],
                    )
                })
                .collect::<Vec<_>>()
        };
        let Some(organisations) = compare(|person| &person.organisation) else {
            return Pair::Unclear(without(|person| &person.organisation));
        };
        if organisations == Likeness::Different {
            return Pair::Separate;
        }
        match (organisations, compare(|person| &person.unit)) {
            (_, None) => Pair::Unclear(without(|person| &person.unit)),
            (_, Some(Likeness::Different)) => Pair::Separate,
            (Likeness::Equal, Some(Likeness::Equal)) => {
                Pair::Broken(FindingCode::SameOrganisationalUnit, vec![one, other])
            }
            _ => Pair::Unclear(vec![(FindingCode::SpellingUnclear, vec![one, other])]),
        }
    }
}
