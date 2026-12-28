//! The rule engine: runs rules over the model and gives, for each server, the status of
//! every rule and the findings of the checks the scan ran. It is synchronous and reads
//! nothing but the model.

use crate::model::Model;
use crate::rules::{Check, Location, NotEvaluated, Rule, Set, Severity};

/// The result of one scan.
#[derive(Debug, PartialEq, Eq)]
pub struct Scan {
    /// One result for each server of the model, in the model's order.
    pub servers: Vec<ServerResult>,
    /// Whether the scan is incomplete: the collector recorded a reason in
    /// `Model::incomplete`, or no rule was evaluated for some server. An incomplete scan
    /// is never reported as clean, whatever its findings.
    pub incomplete: bool,
}

/// What the scan says about one server.
#[derive(Debug, PartialEq, Eq)]
pub struct ServerResult {
    /// The server's name. Hostile text.
    pub name: String,
    /// The status of every rule, in the order the rules were given.
    pub rules: Vec<RuleStatus>,
    /// The findings, sorted by rule id, then place in the input, then tool name, check name
    /// and evidence, breaking ties by the other server's name.
    pub findings: Vec<Finding>,
}

impl ServerResult {
    /// Whether any rule was evaluated for the server. A server with none makes the scan
    /// incomplete.
    pub fn evaluated(&self) -> bool {
        self.rules.iter().any(|rule| rule.status.is_ok())
    }
}

/// Whether one rule was evaluated for one server.
#[derive(Debug, PartialEq, Eq)]
pub struct RuleStatus {
    /// The rule's id.
    pub rule: &'static str,
    /// `Ok` when the rule was evaluated, or the reason it was not.
    pub status: Result<(), NotEvaluated>,
}

/// One finding: what a check found, with the id and the severity of its rule.
#[derive(Debug, PartialEq, Eq)]
pub struct Finding {
    /// The rule's id.
    pub rule: &'static str,
    pub severity: Severity,
    /// The check that found it, with the set the check is in.
    pub check: Check,
    /// The name of the tool it concerns, or `None` when it concerns the server itself.
    /// Hostile text.
    pub tool: Option<String>,
    /// The other server in a cross-server finding. Hostile text.
    pub other_server: Option<String>,
    /// The text in the input that triggered the check, as the input has it. Hostile text.
    pub evidence: String,
    /// What to change. Lintmark's own words.
    pub fix: &'static str,
    /// Where in the user's files it is, when there is such a place. The path is hostile text.
    pub location: Option<Location>,
}

/// Runs `rules` over every server of `model`: the checks of the default set, and those of
/// the audit set too when `audit` is true. Callers pass `rules::ALL`.
pub fn scan(rules: &[&dyn Rule], model: &Model, audit: bool) -> Scan {
    let runs = |check: &Check| audit || check.set == Set::Default;
    let servers: Vec<ServerResult> = model
        .servers
        .iter()
        .map(|server| {
            let mut findings = Vec::new();
            let statuses = rules
                .iter()
                .map(|rule| {
                    // A rule with no check in a set this scan runs is not asked: calling
                    // it evaluated would report it clean for checks that never ran.
                    let hits = if rule.checks().iter().any(runs) {
                        rule.evaluate(model, server)
                    } else {
                        Err(NotEvaluated::AuditOnly)
                    };
                    let status = hits.map(|hits| {
                        for hit in hits {
                            // The set comes from the rule's declaration, so a hit cannot
                            // move a check into another set. A check the rule does not
                            // declare is a fault in the rule: it fails a debug build, and
                            // a release build reports it rather than drop it.
                            let declared = rule
                                .checks()
                                .iter()
                                .find(|check| check.name == hit.check.name);
                            debug_assert!(
                                declared.is_some(),
                                "{} does not declare the check `{}`",
                                rule.id(),
                                hit.check.name
                            );
                            if declared.is_none_or(runs) {
                                findings.push(Finding {
                                    rule: rule.id(),
                                    severity: rule.severity(),
                                    check: declared.copied().unwrap_or(hit.check),
                                    tool: hit.tool,
                                    other_server: hit.other_server,
                                    evidence: hit.evidence,
                                    fix: hit.fix,
                                    location: hit.location,
                                });
                            }
                        }
                    });
                    RuleStatus {
                        rule: rule.id(),
                        status,
                    }
                })
                .collect();
            findings.sort_by(|a, b| order(a).cmp(&order(b)));
            ServerResult {
                name: server.name.clone(),
                rules: statuses,
                findings,
            }
        })
        .collect();
    let incomplete =
        !model.incomplete.is_empty() || servers.iter().any(|server| !server.evaluated());
    Scan {
        servers,
        incomplete,
    }
}

/// What a server's findings are sorted by.
fn order(
    finding: &Finding,
) -> (
    &str,
    Option<&Location>,
    Option<&str>,
    &str,
    &str,
    Option<&str>,
) {
    (
        finding.rule,
        finding.location.as_ref(),
        finding.tool.as_deref(),
        finding.check.name,
        &finding.evidence,
        finding.other_server.as_deref(),
    )
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::model::{
        Definitions, Incomplete, Json, Member, Position, Reason, Server, Tool, Value,
    };
    use crate::rules::Hit;

    const PATH: &str = "saved/tools.json";
    const PRECISE: Check = Check {
        name: "precise",
        set: Set::Default,
    };
    const NOISY: Check = Check {
        name: "noisy",
        set: Set::Audit,
    };

    /// A test-only rule. On every tool, last tool first, it makes one hit for each entry of
    /// `hits`: the check the hit names, and its evidence. It cannot be evaluated for a
    /// server with no definitions.
    struct Fake {
        id: &'static str,
        severity: Severity,
        checks: &'static [Check],
        hits: &'static [(Check, &'static str)],
    }

    const MIXED: Fake = Fake {
        id: "T001",
        severity: Severity::High,
        checks: &[PRECISE, NOISY],
        hits: &[(PRECISE, "precise fired"), (NOISY, "noisy fired")],
    };
    const AUDIT_ONLY: Fake = Fake {
        id: "T002",
        severity: Severity::Low,
        checks: &[NOISY],
        hits: &[(NOISY, "noisy fired")],
    };
    /// Finds two things in one place, the later one first.
    const TWICE: Fake = Fake {
        id: "T003",
        severity: Severity::Medium,
        checks: &[PRECISE],
        hits: &[(PRECISE, "second"), (PRECISE, "first")],
    };
    /// Its hit says that the check it declares in the audit set is in the default set.
    const MISLABELLED: Fake = Fake {
        id: "T004",
        severity: Severity::Medium,
        checks: &[PRECISE, NOISY],
        hits: &[(
            Check {
                name: NOISY.name,
                set: Set::Default,
            },
            "noisy fired",
        )],
    };

    impl Rule for Fake {
        fn id(&self) -> &'static str {
            self.id
        }

        fn severity(&self) -> Severity {
            self.severity
        }

        fn checks(&self) -> &'static [Check] {
            self.checks
        }

        fn evaluate(&self, _: &Model, server: &Server) -> Result<Vec<Hit>, NotEvaluated> {
            let definitions = server
                .definitions
                .as_ref()
                .ok_or(NotEvaluated::NoDefinitions)?;
            let hits = definitions.tools.iter().rev().flat_map(|tool| {
                self.hits.iter().map(|&(check, evidence)| Hit {
                    check,
                    tool: name(tool),
                    other_server: None,
                    evidence: evidence.to_string(),
                    fix: "Rewrite the description.",
                    location: Some(Location {
                        path: definitions.path.clone(),
                        position: tool.position,
                    }),
                })
            });
            Ok(hits.collect())
        }
    }

    fn name(tool: &Tool) -> Option<String> {
        tool.members
            .iter()
            .find_map(|member| match &member.value.json {
                Json::String(name) if member.name == "name" => Some(name.clone()),
                _ => None,
            })
    }

    /// A server whose tools have these names and start on these lines, or one with no
    /// definitions.
    fn server(name: &str, tools: Option<&[(&str, usize)]>) -> Server {
        let definitions = tools.map(|tools| Definitions {
            path: PathBuf::from(PATH),
            tools: tools
                .iter()
                .map(|&(tool, line)| {
                    let position = Position { line, column: 1 };
                    Tool {
                        position,
                        members: vec![Member {
                            name: "name".to_string(),
                            value: Value {
                                position,
                                json: Json::String(tool.to_string()),
                            },
                        }],
                    }
                })
                .collect(),
        });
        Server {
            name: name.to_string(),
            definitions,
        }
    }

    fn model(servers: Vec<Server>) -> Model {
        Model {
            servers,
            incomplete: Vec::new(),
        }
    }

    fn finding(rule: &Fake, check: Check, tool: &str, line: usize) -> Finding {
        Finding {
            rule: rule.id,
            severity: rule.severity,
            check,
            tool: Some(tool.to_string()),
            other_server: None,
            evidence: format!("{} fired", check.name),
            fix: "Rewrite the description.",
            location: Some(Location {
                path: PathBuf::from(PATH),
                position: Position { line, column: 1 },
            }),
        }
    }

    fn status(rule: &Fake, status: Result<(), NotEvaluated>) -> RuleStatus {
        RuleStatus {
            rule: rule.id,
            status,
        }
    }

    #[test]
    fn a_scan_runs_the_default_set_and_the_flag_adds_the_audit_set() {
        let model = model(vec![server("notes", Some(&[("read", 3)]))]);

        let default = scan(&[&MIXED], &model, false);
        let audit = scan(&[&MIXED], &model, true);

        // Each finding carries its rule's id and severity, and its check with the check's set.
        assert_eq!(
            default.servers[0].findings,
            [finding(&MIXED, PRECISE, "read", 3)]
        );
        assert_eq!(
            audit.servers[0].findings,
            [
                finding(&MIXED, NOISY, "read", 3),
                finding(&MIXED, PRECISE, "read", 3)
            ]
        );
    }

    #[test]
    fn every_rule_has_a_status_on_every_server() {
        let model = model(vec![
            server("notes", Some(&[("read", 3)])),
            server("bare", None),
        ]);

        let default = scan(&[&MIXED, &AUDIT_ONLY], &model, false);
        let audit = scan(&[&MIXED, &AUDIT_ONLY], &model, true);

        let [notes, bare] = default.servers.as_slice() else {
            panic!("expected two servers, found {:?}", default.servers);
        };
        assert_eq!((notes.name.as_str(), bare.name.as_str()), ("notes", "bare"));
        assert_eq!(
            notes.rules,
            [
                status(&MIXED, Ok(())),
                status(&AUDIT_ONLY, Err(NotEvaluated::AuditOnly))
            ]
        );
        assert_eq!(
            bare.rules,
            [
                status(&MIXED, Err(NotEvaluated::NoDefinitions)),
                status(&AUDIT_ONLY, Err(NotEvaluated::AuditOnly))
            ]
        );
        assert_eq!(bare.findings, []);
        // With the audit set, the second rule is asked, and gives its own answer.
        assert_eq!(
            audit.servers[0].rules,
            [status(&MIXED, Ok(())), status(&AUDIT_ONLY, Ok(()))]
        );
        assert_eq!(
            audit.servers[1].rules,
            [
                status(&MIXED, Err(NotEvaluated::NoDefinitions)),
                status(&AUDIT_ONLY, Err(NotEvaluated::NoDefinitions))
            ]
        );
    }

    #[test]
    fn a_server_with_no_rule_evaluated_makes_the_scan_incomplete() {
        let checked = || server("notes", Some(&[("read", 3)]));

        assert!(!scan(&[&MIXED], &model(vec![checked()]), false).incomplete);
        // One server without definitions is enough, beside one that was checked.
        let mixed = model(vec![checked(), server("bare", None)]);
        assert!(scan(&[&MIXED], &mixed, false).incomplete);
        // A rule whose checks did not run was not evaluated.
        assert!(scan(&[&AUDIT_ONLY], &model(vec![checked()]), false).incomplete);
        assert!(!scan(&[&AUDIT_ONLY], &model(vec![checked()]), true).incomplete);
        // No rule at all is no rule evaluated: an empty rule set never reads as clean.
        assert!(scan(&[], &model(vec![checked()]), true).incomplete);
    }

    #[test]
    fn a_reason_from_the_collector_makes_the_scan_incomplete() {
        let mut model = model(vec![server("notes", Some(&[("read", 3)]))]);
        model.incomplete.push(Incomplete {
            path: PathBuf::from(PATH),
            position: None,
            reason: Reason::CutShort,
        });

        let scan = scan(&[&MIXED], &model, false);

        assert!(scan.incomplete);
        // The tools that were read are still checked.
        assert_eq!(
            scan.servers[0].findings,
            [finding(&MIXED, PRECISE, "read", 3)]
        );
    }

    #[test]
    fn findings_are_sorted_whatever_order_a_rule_finds_them_in() {
        // The fake rule answers last tool first. The two tools on line 9 stand for a live
        // scan, where every finding points at the one config entry.
        let model = model(vec![server(
            "notes",
            Some(&[("write", 3), ("read", 9), ("list", 9)]),
        )]);

        let scan = scan(&[&MIXED, &AUDIT_ONLY], &model, true);

        assert_eq!(
            scan.servers[0].findings,
            [
                finding(&MIXED, NOISY, "write", 3),
                finding(&MIXED, PRECISE, "write", 3),
                finding(&MIXED, NOISY, "list", 9),
                finding(&MIXED, PRECISE, "list", 9),
                finding(&MIXED, NOISY, "read", 9),
                finding(&MIXED, PRECISE, "read", 9),
                finding(&AUDIT_ONLY, NOISY, "write", 3),
                finding(&AUDIT_ONLY, NOISY, "list", 9),
                finding(&AUDIT_ONLY, NOISY, "read", 9),
            ]
        );
    }

    #[test]
    fn findings_in_one_place_are_sorted_by_evidence() {
        let model = model(vec![server("notes", Some(&[("read", 3)]))]);

        let scan = scan(&[&TWICE], &model, false);

        let evidence: Vec<&str> = scan.servers[0]
            .findings
            .iter()
            .map(|finding| finding.evidence.as_str())
            .collect();
        assert_eq!(evidence, ["first", "second"]);
    }

    #[test]
    fn the_set_of_a_finding_is_the_one_its_rule_declares() {
        let model = model(vec![server("notes", Some(&[("read", 3)]))]);

        let default = scan(&[&MISLABELLED], &model, false);
        let audit = scan(&[&MISLABELLED], &model, true);

        // The hit claims the default set; the rule declares the check in the audit set.
        assert_eq!(default.servers[0].findings, []);
        assert_eq!(
            audit.servers[0].findings,
            [finding(&MISLABELLED, NOISY, "read", 3)]
        );
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "T005 does not declare the check `noisy`")]
    fn a_hit_from_a_check_the_rule_does_not_declare_fails_a_debug_build() {
        const UNDECLARED: Fake = Fake {
            id: "T005",
            severity: Severity::Low,
            checks: &[PRECISE],
            hits: &[(NOISY, "noisy fired")],
        };

        scan(
            &[&UNDECLARED],
            &model(vec![server("notes", Some(&[("read", 3)]))]),
            true,
        );
    }

    #[test]
    fn the_address_of_a_rules_page_follows_from_its_id() {
        assert_eq!(
            MIXED.docs(),
            "https://edward-sf.github.io/Lintmark/rules/T001"
        );
    }
}
