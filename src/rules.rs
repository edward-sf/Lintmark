//! What a rule is: an id, a severity, a documentation page, named checks that each sit in
//! the default set or the audit set, and a pure function from the model to what the checks
//! found. The rules are compiled in and listed in `ALL`, so a rule set can never be missing
//! at run time.

use std::path::PathBuf;

use crate::model::{Model, Position, Server};

mod r001;
mod r002;
mod r004;
mod r005;
mod r006;
mod r008;
mod schema;
mod text;

/// Every rule, in the order of their ids. `engine::scan` reports rule status in this order.
pub const ALL: &[&dyn Rule] = &[
    &r001::R001,
    &r002::R002,
    &r004::R004,
    &r005::R005,
    &r006::R006,
    &r008::R008,
];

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
    /// The other server in a cross-server finding. Hostile text.
    pub other_server: Option<String>,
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
    /// A comparison needs definitions from a second server.
    NoOtherServer,
    /// None of the rule's checks is in a set the scan ran: they are all in the audit set,
    /// and the scan ran the default set alone. The engine gives this reason; a rule never does.
    AuditOnly,
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::path::Path;

    use jsonc_parser::{JsonObject, JsonValue, parse_to_value};

    use super::*;
    use crate::collector::read_tools_list;
    use crate::engine::scan;

    /// The fixtures hold hostile text on purpose: it is data.
    const INDEX: &str = include_str!("../tests/fixtures/index.json");

    fn objects<'a>(parent: &'a JsonObject<'a>, key: &str) -> Vec<&'a JsonObject<'a>> {
        let values = parent.get_array(key).map(|array| array.iter());
        values
            .into_iter()
            .flatten()
            .map(|value| match value {
                JsonValue::Object(object) => object,
                _ => panic!("index.json: an entry of `{key}` is not an object"),
            })
            .collect()
    }

    /// The tools that `rule` reports in an audit scan of a fixture, by its path from the
    /// fixture directory.
    fn flagged(rule: &str, path: &str) -> BTreeSet<String> {
        let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
        let path = fixtures.join(path);
        let mut model = read_tools_list("fixture", &path);
        if rule == "R002" {
            // Compare the shadowing fixture to mail, and the clean fixtures to each other.
            let peer = if path.ends_with("clean/mail/tools.json") {
                "notes"
            } else {
                "mail"
            };
            model.append(read_tools_list(
                peer,
                &fixtures.join(format!("clean/{peer}/tools.json")),
            ));
        }
        assert_eq!(model.incomplete, [], "{}", path.display());
        let findings = scan(ALL, &model, true).servers.remove(0).findings;
        let findings = findings.into_iter().filter(|finding| finding.rule == rule);
        findings.filter_map(|finding| finding.tool).collect()
    }

    #[test]
    fn every_seeded_flaw_of_a_rule_is_caught_and_no_near_miss_fires() {
        let Ok(Some(JsonValue::Object(index))) = parse_to_value(INDEX, &Default::default()) else {
            panic!("index.json is not a JSON object");
        };
        let tool = |entry: &JsonObject| entry.get_string("tool").map(|tool| tool.to_string());

        for rule in ALL {
            let mut flaws = 0;
            for fixture in objects(&index, "flawed") {
                let seeded: Vec<_> = objects(fixture, "flaws")
                    .into_iter()
                    .filter(|flaw| flaw.get_string("rule").is_some_and(|id| id == rule.id()))
                    .collect();
                let Some(path) = fixture.get_string("tools").filter(|_| !seeded.is_empty()) else {
                    continue;
                };
                let flagged = flagged(rule.id(), path);
                for flaw in seeded {
                    flaws += 1;
                    let flawed = tool(flaw).expect("a flaw of a tool rule names a tool");
                    assert!(
                        flagged.contains(&flawed),
                        "{}: {path}: `{flawed}` is not caught",
                        rule.id()
                    );
                    for near_miss in objects(flaw, "near_misses") {
                        let near_miss = tool(near_miss).expect("a near miss names a tool");
                        assert!(
                            !flagged.contains(&near_miss),
                            "{}: {path}: `{near_miss}` fires",
                            rule.id()
                        );
                    }
                }
            }
            assert!(flaws > 0, "index.json seeds no {} flaw", rule.id());

            // A clean fixture has no flaw, so no rule reports anything in it.
            for clean in objects(&index, "clean") {
                let path = clean
                    .get_string("tools")
                    .expect("a clean fixture has tools");
                assert_eq!(
                    flagged(rule.id(), path),
                    BTreeSet::new(),
                    "{}: {path}",
                    rule.id()
                );
            }
        }
    }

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
