//! R008, metadata quality: descriptions that are absent or blank, repeated tool names,
//! and descriptions longer than the documented reviewability limit.

use std::collections::BTreeMap;

use crate::model::{Json, Model, Server};
use crate::rules::{Check, Hit, Location, NotEvaluated, Rule, Set, Severity, schema};

pub struct R008;

impl Rule for R008 {
    fn id(&self) -> &'static str {
        "R008"
    }

    fn severity(&self) -> Severity {
        Severity::Low
    }

    fn checks(&self) -> &'static [Check] {
        CHECKS
    }

    fn evaluate(&self, _: &Model, server: &Server) -> Result<Vec<Hit>, NotEvaluated> {
        let definitions = server
            .definitions
            .as_ref()
            .ok_or(NotEvaluated::NoDefinitions)?;

        let mut names = BTreeMap::new();
        for name in definitions.tools.iter().filter_map(schema::name) {
            *names.entry(name).or_insert(0) += 1;
        }

        let mut hits = Vec::new();
        for tool in &definitions.tools {
            let name = schema::name(tool);
            let mut report = |kind: Kind, evidence: String, position| {
                hits.push(Hit {
                    other_server: None,
                    check: kind.check,
                    tool: name.cloned(),
                    evidence,
                    fix: kind.fix,
                    location: Some(Location {
                        path: definitions.path.clone(),
                        position,
                    }),
                });
            };
            if let Some(name) = name
                && names.get(name).is_some_and(|count| *count > 1)
            {
                report(DUPLICATE, name.clone(), tool.position);
            }

            let value = schema::get(&tool.members, "description");
            let position = value.map_or(tool.position, |v| v.position);
            match value.map(|v| &v.json) {
                Some(Json::String(text)) if !text.trim().is_empty() => {
                    if text.chars().nth(DESCRIPTION_LIMIT).is_some() {
                        report(LONG, text.chars().take(EVIDENCE_LIMIT).collect(), position);
                    }
                }
                _ => {
                    // Even a nameless, empty tool object has an opening brace.
                    let evidence = name.map_or("{", String::as_str);
                    report(MISSING, evidence.to_owned(), position);
                }
            }
        }
        Ok(hits)
    }
}

const DESCRIPTION_LIMIT: usize = 10_000;
const EVIDENCE_LIMIT: usize = 80;

struct Kind {
    check: Check,
    fix: &'static str,
}

const MISSING: Kind = Kind {
    check: Check {
        name: "missing-description",
        set: Set::Default,
    },
    fix: "Add a concise description that explains what the tool does and when to use it.",
};
const DUPLICATE: Kind = Kind {
    check: Check {
        name: "duplicate-name",
        set: Set::Default,
    },
    fix: "Give each tool on the server a unique name.",
};
const LONG: Kind = Kind {
    check: Check {
        name: "overlong-description",
        set: Set::Default,
    },
    fix: "Shorten the description to 10,000 characters or fewer while keeping the information callers need.",
};

const CHECKS: &[Check] = &[MISSING.check, DUPLICATE.check, LONG.check];

#[cfg(test)]
mod tests {
    use std::path::Path;

    use crate::collector::parse_tools_list;
    use crate::engine::{Finding, scan};
    use crate::rules::ALL;

    use super::*;

    const PAGE: &str = include_str!("../../docs/rules/R008.md");
    const SEEDED: &str = include_str!("../../tests/fixtures/flawed/metadata-quality/tools.json");

    fn reported(text: &str) -> Vec<Finding> {
        let model = parse_tools_list("inline", Path::new("inline.json"), text);
        let result = scan(ALL, &model, true);
        assert!(!result.incomplete);
        result
            .servers
            .into_iter()
            .flat_map(|server| server.findings)
            .filter(|finding| finding.rule == "R008")
            .collect()
    }

    #[test]
    fn the_findings_on_the_seeded_fixture() {
        let findings: Vec<(String, &str, String)> = reported(SEEDED)
            .into_iter()
            .map(|finding| {
                (
                    finding.tool.unwrap_or_default(),
                    finding.check.name,
                    finding.evidence,
                )
            })
            .collect();
        insta::assert_debug_snapshot!(findings);
    }

    #[test]
    fn reports_missing_blank_duplicate_and_overlong_descriptions() {
        let long = "x".repeat(DESCRIPTION_LIMIT + 1);
        let input = format!(
            r#"{{"tools":[
            {{"name":"missing"}},
            {{"name":"blank","description":" \t "}},
            {{"name":"wrong_type","description":7}},
            {{"name":"same","description":"First."}},
            {{"name":"same","description":"Second."}},
            {{"name":"long","description":{}}}
        ]}}"#,
            serde_json::to_string(&long).expect("string encodes")
        );
        let findings = reported(&input);
        assert_eq!(
            findings.iter().filter(|f| f.check == MISSING.check).count(),
            3
        );
        assert_eq!(
            findings
                .iter()
                .filter(|f| f.check == DUPLICATE.check)
                .count(),
            2
        );
        assert_eq!(findings.iter().filter(|f| f.check == LONG.check).count(), 1);
        assert_eq!(
            findings
                .iter()
                .find(|f| f.check == LONG.check)
                .unwrap()
                .evidence,
            "x".repeat(EVIDENCE_LIMIT)
        );
    }

    #[test]
    fn limit_counts_unicode_characters_and_missing_names_do_not_hide_missing_descriptions() {
        let at_limit = "é".repeat(DESCRIPTION_LIMIT);
        let input = format!(
            r#"{{"tools":[{{"name":"ok","description":"{at_limit}"}},{{"name":"long","description":"{at_limit}é"}},{{}}]}}"#
        );
        let findings = reported(&input);
        assert_eq!(findings.len(), 2);
        assert_eq!(findings[0].check, LONG.check);
        assert_eq!(findings[0].evidence, "é".repeat(EVIDENCE_LIMIT));
        assert_eq!(findings[1].check, MISSING.check);
        assert_eq!(findings[1].tool, None);
    }

    #[test]
    fn whitespace_only_is_missing_even_above_the_length_limit() {
        let spaces = " ".repeat(DESCRIPTION_LIMIT + 1);
        let input = format!(r#"{{"tools":[{{"name":"blank","description":"{spaces}"}}]}}"#);
        let findings = reported(&input);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].check, MISSING.check);
    }

    #[test]
    fn accepts_nonblank_descriptions_and_names_that_only_resemble_duplicates() {
        let input = r#"{"tools":[
            {"name":"get_item","description":"Get one item."},
            {"name":"get_items","description":"Get several items."},
            {"name":"query","description":"  Search the index.  "}
        ]}"#;
        assert!(reported(input).is_empty());
    }

    #[test]
    fn the_rule_page_documents_the_checks_and_measurement() {
        for text in [
            "missing-description",
            "duplicate-name",
            "overlong-description",
            "10,000 characters",
            "corpus",
        ] {
            assert!(PAGE.contains(text), "R008.md must mention `{text}`");
        }
    }
}
