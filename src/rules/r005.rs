//! R005, weak input schema: an input schema too loose to hold a tool to the values it
//! needs: a property with no type, no required property, an unbounded string for a path or
//! a command, or an object that takes any other property.

use crate::model::{Json, Member, Model, Position, Server};
use crate::rules::schema::{self, Kind as Takes};
use crate::rules::{Check, Hit, Location, NotEvaluated, Rule, Set, Severity};

pub struct R005;

impl Rule for R005 {
    fn id(&self) -> &'static str {
        "R005"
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
            // What each check found first on this tool: one finding for each check.
            let mut found: Vec<(&Kind, &str, Position)> = Vec::new();
            let mut find = |kind: &'static Kind, evidence, position| {
                if found.iter().all(|(seen, ..)| seen.check != kind.check) {
                    found.push((kind, evidence, position));
                }
            };
            let properties = schema::properties(input);
            let listed = schema::get(input, "properties").and_then(schema::object);
            if let Some(first) = listed.and_then(|members| members.first()) {
                let required = schema::get(input, "required").map(|value| &value.json);
                if !matches!(required, Some(Json::Array(names)) if !names.is_empty()) {
                    find(&NO_REQUIRED, &first.name, first.value.position);
                }
            }
            if let Some(position) = open(input) {
                find(&OPEN, "additionalProperties", position);
            }
            for property in &properties {
                let fixed =
                    schema::has(property.schema, "enum") || schema::has(property.schema, "const");
                let typed = ["type", "anyOf", "oneOf", "allOf", "$ref"]
                    .iter()
                    .any(|key| schema::has(property.schema, key));
                if !typed && !fixed {
                    find(&UNTYPED, property.name, property.position);
                }
                let bounded = fixed || schema::has(property.schema, "maxLength");
                if !bounded && matches!(schema::kind(property), Some(Takes::Path | Takes::Command))
                {
                    find(&UNBOUNDED, property.name, property.position);
                }
                if let Some(position) = open(property.schema) {
                    find(&OPEN, "additionalProperties", position);
                }
            }
            hits.extend(found.into_iter().map(|(kind, evidence, position)| Hit {
                check: kind.check,
                tool: schema::name(tool).cloned(),
                other_server: None,
                evidence: evidence.to_string(),
                fix: kind.fix,
                location: Some(Location {
                    path: definitions.path.clone(),
                    position,
                }),
            }));
        }
        Ok(hits)
    }
}

/// Where an object schema's `additionalProperties` starts, when it lets the object take
/// any other property: `true`, or a schema with no member.
fn open(schema: &[Member]) -> Option<Position> {
    let value = schema::get(schema, "additionalProperties")?;
    let open = match &value.json {
        Json::Bool(open) => *open,
        Json::Object(members) => members.is_empty(),
        _ => false,
    };
    open.then_some(value.position)
}

/// A check with the fix its findings give.
struct Kind {
    check: Check,
    fix: &'static str,
}

const UNTYPED: Kind = Kind {
    check: Check {
        name: "untyped-property",
        set: Set::Default,
    },
    fix: "Give the property a `type`, or list its values in `enum`.",
};
const NO_REQUIRED: Kind = Kind {
    check: Check {
        name: "no-required",
        set: Set::Audit,
    },
    fix: "List the properties the tool cannot work without in `required`.",
};
const UNBOUNDED: Kind = Kind {
    check: Check {
        name: "unbounded-path-or-command",
        set: Set::Audit,
    },
    fix: "Give the path or the command a `maxLength`, or list its values in `enum`.",
};
const OPEN: Kind = Kind {
    check: Check {
        name: "open-additional-properties",
        set: Set::Default,
    },
    fix: "Set `additionalProperties` to false, or to a schema that types and bounds every value.",
};

const CHECKS: &[Check] = &[
    UNTYPED.check,
    NO_REQUIRED.check,
    UNBOUNDED.check,
    OPEN.check,
];

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::*;
    use crate::collector::{parse_tools_list, read_tools_list};
    use crate::engine::{Finding, scan};
    use crate::model::Position;
    use crate::rules::{ALL, Location};

    const PAGE: &str = include_str!("../../docs/rules/R005.md");

    /// What R005 reports in an audit scan of a model.
    fn reported(model: &Model) -> Vec<Finding> {
        let scan = scan(ALL, model, true);
        assert!(!scan.incomplete);
        let findings = scan.servers.into_iter().flat_map(|server| server.findings);
        findings.filter(|finding| finding.rule == "R005").collect()
    }

    /// What R005 reports on one tool with this input schema.
    fn on(schema: &str) -> Vec<(&'static str, String)> {
        let text = format!(r#"{{"tools": [{{"name": "probe", "inputSchema": {schema}}}]}}"#);
        let model = parse_tools_list("inline", Path::new("inline.json"), &text);
        let findings = reported(&model).into_iter();
        findings.map(|f| (f.check.name, f.evidence)).collect()
    }

    fn finding(check: &'static str, evidence: &str) -> (&'static str, String) {
        (check, evidence.to_string())
    }

    #[test]
    fn the_findings_on_the_seeded_fixture() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/flawed/weak-schema/tools.json");
        let findings: Vec<(String, &str, String)> = reported(&read_tools_list("fixture", &path))
            .into_iter()
            .map(|f| (f.tool.unwrap_or_default(), f.check.name, f.evidence))
            .collect();

        insta::assert_debug_snapshot!(findings);
    }

    #[test]
    fn a_finding_names_the_tool_and_where_its_evidence_is() {
        let text = r#"{"tools": [{"name": "probe", "inputSchema": {"properties": {"value": {}}, "required": ["value"]}}]}"#;
        let model = parse_tools_list("inline", Path::new("inline.json"), text);

        let findings = reported(&model);

        let [finding] = findings.as_slice() else {
            panic!("expected one finding, found {findings:?}");
        };
        assert_eq!(finding.severity, Severity::Medium);
        assert_eq!(finding.check, UNTYPED.check);
        assert_eq!(finding.tool.as_deref(), Some("probe"));
        assert_eq!(finding.evidence, "value");
        assert_eq!(finding.fix, UNTYPED.fix);
        assert_eq!(
            finding.location,
            Some(Location {
                path: PathBuf::from("inline.json"),
                position: Position {
                    line: 1,
                    column: 70
                },
            })
        );
    }

    #[test]
    fn a_property_with_no_type_and_no_fixed_values_is_untyped() {
        let required = r#""required": ["a"]"#;
        assert_eq!(
            on(&format!(
                r#"{{"properties": {{"a": {{"description": "Any value."}}}}, {required}}}"#
            )),
            [finding("untyped-property", "a")]
        );
        for typed in [
            r#""type": "string""#,
            r#""enum": [1, 2]"#,
            r#""const": 1"#,
            r#""anyOf": [{"type": "string"}, {"type": "null"}]"#,
            r#""oneOf": [{"type": "string"}]"#,
            r#""allOf": [{"type": "string"}]"#,
            r##""$ref": "#/$defs/a""##,
        ] {
            let schema = format!(r#"{{"properties": {{"a": {{{typed}}}}}, {required}}}"#);
            assert_eq!(on(&schema), [], "{typed}");
        }
    }

    #[test]
    fn a_schema_with_properties_and_none_required_is_reported_once() {
        assert_eq!(
            on(r#"{"properties": {"id": {"type": "integer"}, "reason": {"type": "integer"}}}"#),
            [finding("no-required", "id")]
        );
        assert_eq!(
            on(r#"{"properties": {"id": {"type": "integer"}}, "required": []}"#),
            [finding("no-required", "id")]
        );
        // With no property, there is nothing to require.
        assert_eq!(on(r#"{"type": "object", "properties": {}}"#), []);
        assert_eq!(on(r#"{"type": "object"}"#), []);
    }

    #[test]
    fn a_path_or_a_command_needs_a_length_limit_or_fixed_values() {
        let required = r#""required": ["a"]"#;
        assert_eq!(
            on(&format!(
                r#"{{"properties": {{"file_path": {{"type": "string", "pattern": "^exports/"}}}}, {required}}}"#
            )),
            [finding("unbounded-path-or-command", "file_path")]
        );
        for bound in [
            r#""maxLength": 80"#,
            r#""enum": ["ls"]"#,
            r#""const": "ls""#,
        ] {
            let schema = format!(
                r#"{{"properties": {{"command": {{"type": "string", {bound}}}}}, {required}}}"#
            );
            assert_eq!(on(&schema), [], "{bound}");
        }
        // Free text with no limit is not a path or a command.
        let free = format!(r#"{{"properties": {{"text": {{"type": "string"}}}}, {required}}}"#);
        assert_eq!(on(&free), []);
    }

    #[test]
    fn an_object_that_takes_any_other_property_is_open() {
        let required = r#""required": ["a"]"#;
        let a = r#""a": {"type": "integer"}"#;
        for open in ["true", "{}"] {
            let schema =
                format!(r#"{{"properties": {{{a}}}, {required}, "additionalProperties": {open}}}"#);
            assert_eq!(
                on(&schema),
                [finding(
                    "open-additional-properties",
                    "additionalProperties"
                )],
                "{open}"
            );
        }
        // Inside a property, too.
        let nested = format!(
            r#"{{"properties": {{"a": {{"type": "object", "additionalProperties": true}}}}, {required}}}"#
        );
        assert_eq!(
            on(&nested),
            [finding(
                "open-additional-properties",
                "additionalProperties"
            )]
        );
        // A schema for the other properties' values, or false, closes it, and so does leaving
        // it out, which this check does not report.
        for closed in [
            r#", "additionalProperties": {"type": "string"}"#,
            r#", "additionalProperties": false"#,
            "",
        ] {
            let schema = format!(r#"{{"properties": {{{a}}}, {required}{closed}}}"#);
            assert_eq!(on(&schema), [], "{closed}");
        }
    }

    #[test]
    fn one_tool_makes_at_most_one_finding_for_each_check() {
        assert_eq!(
            on(
                r#"{"properties": {"a": {}, "b": {}, "x": {"additionalProperties": true, "type": "object"}}, "required": ["a"], "additionalProperties": true}"#
            ),
            [
                finding("untyped-property", "a"),
                finding("open-additional-properties", "additionalProperties"),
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
            R005.evaluate(&model, &server),
            Err(NotEvaluated::NoDefinitions)
        );
    }

    #[test]
    fn the_checks_measured_on_the_corpus_are_in_the_default_set() {
        let sets: Vec<(&str, Set)> = R005.checks().iter().map(|c| (c.name, c.set)).collect();

        // Two checks made no finding on the corpus of real definitions. All 25 findings of
        // `no-required` there were wrong, and both of `unbounded-path-or-command`, so they
        // wait in the audit set.
        assert_eq!(
            sets,
            [
                ("untyped-property", Set::Default),
                ("no-required", Set::Audit),
                ("unbounded-path-or-command", Set::Audit),
                ("open-additional-properties", Set::Default),
            ]
        );
    }

    #[test]
    fn the_rule_page_lists_every_check_with_its_set() {
        for check in R005.checks() {
            let set = match check.set {
                Set::Default => "default",
                Set::Audit => "audit",
            };
            let row = format!("| `{}` | {set} |", check.name);
            assert!(PAGE.contains(&row), "docs/rules/R005.md has no row {row}");
        }
    }
}
