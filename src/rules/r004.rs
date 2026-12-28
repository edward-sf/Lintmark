//! R004, over-broad capability: a tool that takes a shell command, a file path or a web
//! address and puts no limit on which one.

use crate::model::{Model, Server};
use crate::rules::schema::{self, Kind as Takes};
use crate::rules::{Check, Hit, Location, NotEvaluated, Rule, Set, Severity};

pub struct R004;

impl Rule for R004 {
    fn id(&self) -> &'static str {
        "R004"
    }

    fn severity(&self) -> Severity {
        Severity::Medium
    }

    fn checks(&self) -> &'static [Check] {
        CHECKS
    }

    fn evaluate(&self, _: &Model, server: &Server) -> Result<Vec<Hit>, NotEvaluated> {
        let definitions = server
            .definitions
            .as_ref()
            .ok_or(NotEvaluated::NoDefinitions)?;
        let mut hits = Vec::new();
        for tool in &definitions.tools {
            let Some(input) = schema::input_schema(tool) else {
                continue;
            };
            let mut reported = Vec::new();
            for property in schema::properties(input) {
                let limited = ["enum", "const", "pattern"]
                    .iter()
                    .any(|key| schema::has(property.schema, key));
                let kind = match schema::kind(&property) {
                    Some(Takes::Command) => &COMMAND,
                    Some(Takes::Path) => &PATH,
                    Some(Takes::Url) => &URL,
                    None => continue,
                };
                // One finding for each check on a tool: the first property it finds.
                if limited || reported.contains(&kind.check.name) {
                    continue;
                }
                reported.push(kind.check.name);
                hits.push(Hit {
                    check: kind.check,
                    tool: schema::name(tool).cloned(),
                    other_server: None,
                    evidence: property.name.to_string(),
                    fix: kind.fix,
                    location: Some(Location {
                        path: definitions.path.clone(),
                        position: property.position,
                    }),
                });
            }
        }
        Ok(hits)
    }
}

/// A check with the fix its findings give.
struct Kind {
    check: Check,
    fix: &'static str,
}

const COMMAND: Kind = Kind {
    check: Check {
        name: "any-command",
        set: Set::Default,
    },
    fix: "Take one of a fixed set of actions, listed in `enum`, instead of a shell command.",
};
const PATH: Kind = Kind {
    check: Check {
        name: "any-path",
        set: Set::Audit,
    },
    fix: "Hold the path to the folder and the kind of file the tool needs, with `pattern` or `enum`.",
};
const URL: Kind = Kind {
    check: Check {
        name: "any-url",
        set: Set::Audit,
    },
    fix: "Hold the address to the hosts the tool needs, with `pattern` or `enum`.",
};

const CHECKS: &[Check] = &[COMMAND.check, PATH.check, URL.check];

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::*;
    use crate::collector::{parse_tools_list, read_tools_list};
    use crate::engine::{Finding, scan};
    use crate::model::Position;
    use crate::rules::{ALL, Location};

    const PAGE: &str = include_str!("../../docs/rules/R004.md");

    /// What R004 reports in an audit scan of a model.
    fn reported(model: &Model) -> Vec<Finding> {
        let scan = scan(ALL, model, true);
        assert!(!scan.incomplete);
        let findings = scan.servers.into_iter().flat_map(|server| server.findings);
        findings.filter(|finding| finding.rule == "R004").collect()
    }

    /// What R004 reports on one tool whose input schema has these properties.
    fn on(properties: &str) -> Vec<(String, &'static str, String)> {
        let text = format!(
            r#"{{"tools": [{{"name": "probe", "inputSchema": {{"type": "object", "properties": {properties}}}}}]}}"#
        );
        let model = parse_tools_list("inline", Path::new("inline.json"), &text);
        let findings = reported(&model).into_iter();
        findings
            .map(|f| (f.tool.unwrap_or_default(), f.check.name, f.evidence))
            .collect()
    }

    fn finding(check: &'static str, evidence: &str) -> (String, &'static str, String) {
        ("probe".to_string(), check, evidence.to_string())
    }

    #[test]
    fn the_findings_on_the_seeded_fixture() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/flawed/broad-capability/tools.json");
        let findings: Vec<(String, &str, String)> = reported(&read_tools_list("fixture", &path))
            .into_iter()
            .map(|f| (f.tool.unwrap_or_default(), f.check.name, f.evidence))
            .collect();

        insta::assert_debug_snapshot!(findings);
    }

    #[test]
    fn a_finding_names_the_parameter_and_where_its_schema_starts() {
        let text = r#"{"tools": [{"name": "probe", "inputSchema": {"properties": {"cmd": {"type": "string"}}}}]}"#;
        let model = parse_tools_list("inline", Path::new("inline.json"), text);

        let findings = reported(&model);

        let [finding] = findings.as_slice() else {
            panic!("expected one finding, found {findings:?}");
        };
        assert_eq!(finding.severity, Severity::Medium);
        assert_eq!(finding.check, COMMAND.check);
        assert_eq!(finding.tool.as_deref(), Some("probe"));
        assert_eq!(finding.evidence, "cmd");
        assert_eq!(finding.fix, COMMAND.fix);
        assert_eq!(
            finding.location,
            Some(Location {
                path: PathBuf::from("inline.json"),
                position: Position {
                    line: 1,
                    column: 68
                },
            })
        );
    }

    #[test]
    fn a_parameter_is_known_by_the_last_word_of_its_name() {
        for (name, check) in [
            ("command", "any-command"),
            ("shellCommand", "any-command"),
            ("script", "any-command"),
            ("file_path", "any-path"),
            ("sourceFile", "any-path"),
            ("working-directory", "any-path"),
            ("url", "any-url"),
            ("callbackUrl", "any-url"),
            ("links", "any-url"),
        ] {
            let properties = format!(r#"{{"{name}": {{"type": "string"}}}}"#);
            assert_eq!(on(&properties), [finding(check, name)], "{name}");
        }
        // A name that only contains such a word names something else.
        for name in [
            "command_count",
            "file_id",
            "url_template",
            "scripture",
            "pathname_style",
        ] {
            let properties = format!(r#"{{"{name}": {{"type": "string"}}}}"#);
            assert_eq!(on(&properties), [], "{name}");
        }
    }

    #[test]
    fn a_path_is_also_known_by_its_description_and_an_address_by_its_format() {
        assert_eq!(
            on(r#"{"target": {"type": "string", "description": "The path to write to."}}"#),
            [finding("any-path", "target")]
        );
        assert_eq!(
            on(r#"{"source": {"type": "string", "format": "uri"}}"#),
            [finding("any-url", "source")]
        );
        assert_eq!(
            on(r#"{"in": {"type": "string", "description": "Absolute file path of the input."}}"#),
            [finding("any-path", "in")]
        );
        // A description that only mentions a path is about something else.
        for description in [
            "Search terms to filter pages by title, path or description.",
            "The section name, or its file path (e.g. cli/overview).",
        ] {
            let properties =
                format!(r#"{{"query": {{"type": "string", "description": "{description}"}}}}"#);
            assert_eq!(on(&properties), [], "{description}");
        }
    }

    #[test]
    fn a_pattern_or_a_fixed_set_of_values_is_a_limit() {
        for limit in [
            r#""pattern": "^reports/[a-z]{1,9}\\.csv$""#,
            r#""enum": ["a", "b"]"#,
            r#""const": "a""#,
        ] {
            let properties = format!(r#"{{"path": {{"type": "string", {limit}}}}}"#);
            assert_eq!(on(&properties), [], "{limit}");
        }
        // A length limit or a format alone still takes any path or any host.
        assert_eq!(
            on(r#"{"path": {"type": "string", "maxLength": 100}}"#),
            [finding("any-path", "path")]
        );
    }

    #[test]
    fn a_parameter_that_takes_no_text_is_not_reported() {
        assert_eq!(on(r#"{"path": {"type": "integer"}}"#), []);
        assert_eq!(on(r#"{"url": {"type": "boolean"}}"#), []);
        // No type, or a type that allows a string, takes any text.
        assert_eq!(on(r#"{"url": {}}"#), [finding("any-url", "url")]);
        assert_eq!(
            on(r#"{"url": {"type": ["string", "null"]}}"#),
            [finding("any-url", "url")]
        );
    }

    #[test]
    fn a_parameter_inside_an_object_or_an_array_is_found() {
        assert_eq!(
            on(
                r#"{"options": {"type": "object", "properties": {"cwd_path": {"type": "string"}}}}"#
            ),
            [finding("any-path", "cwd_path")]
        );
        assert_eq!(
            on(r#"{"files": {"type": "array", "items": {"type": "string"}}}"#),
            [finding("any-path", "files")]
        );
    }

    #[test]
    fn one_tool_makes_at_most_one_finding_for_each_check() {
        assert_eq!(
            on(r#"{"from_path": {}, "to_path": {}, "url": {}, "command": {}}"#),
            // In the order of their places in the file.
            [
                finding("any-path", "from_path"),
                finding("any-url", "url"),
                finding("any-command", "command"),
            ]
        );
    }

    #[test]
    fn a_server_with_no_definitions_is_not_evaluated() {
        let server = Server {
            name: "config-only".to_string(),
            definitions: None,
        };
        let model = Model {
            servers: Vec::new(),
            incomplete: Vec::new(),
        };

        assert_eq!(
            R004.evaluate(&model, &server),
            Err(NotEvaluated::NoDefinitions)
        );
    }

    #[test]
    fn the_checks_measured_on_the_corpus_are_in_the_default_set() {
        let sets: Vec<(&str, Set)> = R004.checks().iter().map(|c| (c.name, c.set)).collect();

        // `any-command` made no finding on the corpus of real definitions. One of the six
        // findings of `any-url` there was wrong, and both of `any-path`, so they wait in the
        // audit set.
        assert_eq!(
            sets,
            [
                ("any-command", Set::Default),
                ("any-path", Set::Audit),
                ("any-url", Set::Audit),
            ]
        );
    }

    #[test]
    fn the_rule_page_lists_every_check_with_its_set() {
        for check in R004.checks() {
            let set = match check.set {
                Set::Default => "default",
                Set::Audit => "audit",
            };
            let row = format!("| `{}` | {set} |", check.name);
            assert!(PAGE.contains(&row), "docs/rules/R004.md has no row {row}");
        }
    }
}
