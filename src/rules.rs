//! What a rule is: an id, a severity, a documentation page, named checks that each sit in
//! the default set or the audit set, and a pure function from the model to what the checks
//! found. The rules are compiled in and listed in `ALL`, so a rule set can never be missing
//! at run time.

use std::path::PathBuf;

use crate::model::{Model, Position, Server};

mod r001;

/// Every rule, in the order of their ids. `engine::scan` reports rule status in this order.
pub const ALL: &[&dyn Rule] = &[&r001::R001];

/// One rule. A released id is never reused, renumbered or given a different meaning.
pub trait Rule {
    /// The stable id, such as `R001`.
    fn id(&self) -> &'static str;

    /// The severity of every finding the rule makes.
    fn severity(&self) -> Severity;

    /// The rule's checks: one or more, each with a name that is unique within the rule.
    fn checks(&self) -> &'static [Check];

    /// What the rule's checks find on `server`, from every check in either set, or the
    /// reason the rule cannot be evaluated for that server. The whole model is given
    /// because a rule may compare servers. This is a pure function: no I/O, and the same
    /// model gives the same answer. A rule that cannot judge a server returns the reason,
    /// never an empty list.
    fn evaluate(&self, model: &Model, server: &Server) -> Result<Vec<Hit>, NotEvaluated>;

    /// The address of the rule's documentation page. It follows from the id, so that no
    /// rule can name a page other than its own.
    fn docs(&self) -> String {
        format!("https://edward-sf.github.io/Lintmark/rules/{}", self.id())
    }
}

/// How serious a finding is. The order is the order of seriousness: `Low < Medium < High`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, clap::ValueEnum)]
pub enum Severity {
    Low,
    Medium,
    High,
}

impl Severity {
    /// The severity as reports and `--fail-on` write it.
    pub fn name(self) -> &'static str {
        match self {
            Severity::Low => "low",
            Severity::Medium => "medium",
            Severity::High => "high",
        }
    }
}

/// The set a check is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Set {
    /// What every scan runs: checks measured on real definitions and wrong fewer than one
    /// time in ten.
    Default,
    /// Added on request, for a person reviewing one server by hand. A new check starts here.
    Audit,
}

/// One named check of a rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Check {
    pub name: &'static str,
    pub set: Set,
}

/// One thing a check found. It holds only what the check knows; the engine adds the rule's
/// id and severity to make a `Finding`.
#[derive(Debug, PartialEq, Eq)]
pub struct Hit {
    /// The check that found it: one of the checks the rule declares. The engine takes the
    /// set from the rule's declaration, by the check's name.
    pub check: Check,
    /// The name of the tool it concerns, or `None` when it concerns the server itself.
    /// Hostile text.
    pub tool: Option<String>,
    /// The text in the input that triggered the check, quoted as the input has it. Hostile
    /// text: a reporter escapes it.
    pub evidence: String,
    /// What to change. Lintmark's own words, never text from the input.
    pub fix: &'static str,
    /// Where in the user's files it is, when there is such a place.
    pub location: Option<Location>,
}

/// A place in one of the user's files.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Location {
    /// The file, as it was given.
    pub path: PathBuf,
    pub position: Position,
}

/// Why a rule was not evaluated for a server.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotEvaluated {
    /// No tool definitions were collected for the server.
    NoDefinitions,
    /// None of the rule's checks is in a set the scan ran: they are all in the audit set,
    /// and the scan ran the default set alone. The engine gives this reason; a rule never does.
    AuditOnly,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rule_ids() {
        let ids: Vec<&str> = ALL.iter().map(|rule| rule.id()).collect();

        assert!(
            ids.windows(2).all(|pair| pair[0] < pair[1]),
            "rule ids are unique and in order: {ids:?}"
        );
        // Guarantee 5: an id that changes or goes missing shows as a change to this snapshot.
        insta::assert_debug_snapshot!(ids);
    }

    #[test]
    fn a_higher_severity_is_greater() {
        assert!(Severity::Low < Severity::Medium && Severity::Medium < Severity::High);
    }

    #[test]
    fn every_rule_declares_a_check() {
        for rule in ALL {
            assert!(!rule.checks().is_empty(), "{} has no check", rule.id());
        }
    }
}
