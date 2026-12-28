//! R008, metadata quality: descriptions that are absent or blank, repeated tool names,
//! and descriptions longer than the documented reviewability limit.

use std::collections::BTreeMap;

use crate::model::{Json, Model, Server};
use crate::rules::{Check, Hit, NotEvaluated, Rule, Set, Severity};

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

        let mut hits = Vec::new();
        let mut names: BTreeMap<&str, usize> = BTreeMap::new();
        for tool in &definitions.tools {
            if let Some(name) = name(tool) {
                *names.entry(name).or_default() += 1;
            }

            let tool_name = name(tool).cloned();
            match member(tool, "description") {
                None => {
                    if let Some(name) = &tool_name {
                        hits.push(hit(
                            MISSING,
                            tool_name.clone(),
                            name,
                            Some(tool.position),
                            &definitions.path,
                        ));
                    }
                }
                Some(value) => match &value.json {
                    Json::String(description) if description.trim().is_empty() => hits.push(hit(
                        MISSING,
                        tool_name,
                        description,
                        Some(value.position),
                        &definitions.path,
                    )),
                    Json::String(description)
                        if description.chars().count() > DESCRIPTION_LIMIT =>
                    {
                        let evidence: String = description.chars().take(EVIDENCE_LIMIT).collect();
                        hits.push(hit(
                            LONG,
                            tool_name,
                            &evidence,
                            Some(value.position),
                            &definitions.path,
                        ));
                    }
                    Json::String(_) => {}
                    _ => {
                        if let Some(name) = &tool_name {
                            hits.push(hit(
                                MISSING,
                                tool_name.clone(),
                                name,
                                Some(value.position),
                                &definitions.path,
                            ));
                        }
                    }
                },
            }
        }

        for tool in &definitions.tools {
            let Some(tool_name) = name(tool) else {
                continue;
            };
            if names
                .get(tool_name.as_str())
                .is_some_and(|count| *count > 1)
            {
                hits.push(hit(
                    DUPLICATE,
                    Some(tool_name.clone()),
                    tool_name,
                    Some(tool.position),
                    &definitions.path,
                ));
            }
        }
        Ok(hits)
    }
}

const DESCRIPTION_LIMIT: usize = 10_000;
const EVIDENCE_LIMIT: usize = 80;

fn member<'a>(tool: &'a crate::model::Tool, key: &str) -> Option<&'a crate::model::Value> {
    tool.members
        .iter()
        .find(|member| member.name == key)
        .map(|member| &member.value)
}

fn name(tool: &crate::model::Tool) -> Option<&String> {
    match &member(tool, "name")?.json {
        Json::String(name) => Some(name),
        _ => None,
    }
}

fn hit(
    kind: Kind,
    tool: Option<String>,
    evidence: &str,
    position: Option<crate::model::Position>,
    path: &std::path::Path,
) -> Hit {
    Hit {
        check: kind.check,
        tool,
        evidence: evidence.to_owned(),
        fix: kind.fix,
        location: position.map(|position| crate::rules::Location {
            path: path.to_owned(),
            position,
        }),
    }
}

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
