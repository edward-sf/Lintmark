//! The JSON reporter: turns a scan's result into the JSON report that `docs/json-report.md`
//! documents. It is synchronous and reads nothing but the scan and the model.

use std::fmt::Write;
use std::path::{MAIN_SEPARATOR, Path};

use serde::Serialize;

use crate::engine::{Finding, Scan, ServerResult};
use crate::model::{Model, Position, Reason};
use crate::rules::{NotEvaluated, Set, Severity};

/// The report of one scan. The same scan and model give the same bytes: the order is the
/// engine's, and there is no timestamp and no absolute path (invariant 3).
pub fn report(scan: &Scan, model: &Model) -> String {
    let mut reasons: Vec<Incomplete> = model.incomplete.iter().map(incomplete).collect();
    let unevaluated = scan.servers.iter().filter(|server| !server.evaluated());
    reasons.extend(unevaluated.map(|server| Incomplete {
        reason: "no-rule-evaluated",
        server: Some(&server.name),
        ..Incomplete::default()
    }));
    let report = Report {
        incomplete: scan.incomplete,
        reasons,
        servers: scan.servers.iter().map(server).collect(),
    };
    // Serializing structs with string keys cannot fail; an empty report would be read as
    // no findings, so a failure is still written as an incomplete one.
    let text = serde_json::to_string_pretty(&report)
        .unwrap_or_else(|_| r#"{"incomplete": true, "reasons": [], "servers": []}"#.to_string());
    ascii(&text) + "\n"
}

#[derive(Serialize)]
struct Report<'a> {
    incomplete: bool,
    reasons: Vec<Incomplete<'a>>,
    servers: Vec<Server<'a>>,
}

/// One reason the scan is incomplete. Every key is always written, as `null` when it does
/// not apply to the reason.
#[derive(Serialize, Default)]
struct Incomplete<'a> {
    reason: &'static str,
    path: Option<String>,
    line: Option<usize>,
    column: Option<usize>,
    /// Hostile text: the kind of read failure, the parser's message or the duplicate key.
    detail: Option<&'a str>,
    /// Where a duplicate key is first written.
    first: Option<Place>,
    /// The server no rule was evaluated for. Hostile text.
    server: Option<&'a str>,
}

#[derive(Serialize)]
struct Place {
    line: usize,
    column: usize,
}

#[derive(Serialize)]
struct Server<'a> {
    name: &'a str,
    score: Score,
    rules: Vec<Status>,
    findings: Vec<Found<'a>>,
}

#[derive(Serialize)]
struct Score {
    findings: usize,
    high: usize,
    medium: usize,
    low: usize,
    highest: Option<&'static str>,
}

#[derive(Serialize)]
struct Status {
    rule: &'static str,
    status: &'static str,
    reason: Option<&'static str>,
}

#[derive(Serialize)]
struct Found<'a> {
    rule: &'static str,
    check: &'static str,
    set: &'static str,
    severity: &'static str,
    tool: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    other_server: Option<&'a str>,
    evidence: &'a str,
    fix: &'static str,
    location: Option<Location>,
}

#[derive(Serialize)]
struct Location {
    path: String,
    line: usize,
    column: usize,
}

fn incomplete(incomplete: &crate::model::Incomplete) -> Incomplete<'_> {
    let (reason, detail, first) = match &incomplete.reason {
        Reason::Unreadable(kind) => ("unreadable", Some(kind.as_str()), None),
        Reason::NotJson(message) => ("not-json", Some(message.as_str()), None),
        Reason::DuplicateKey { key, first } => ("duplicate-key", Some(key.as_str()), Some(*first)),
        Reason::TooDeep => ("too-deep", None, None),
        Reason::NoTools => ("no-tools", None, None),
        Reason::WrongType => ("wrong-type", None, None),
        Reason::NotATool => ("not-a-tool", None, None),
        Reason::CutShort => ("cut-short", None, None),
    };
    Incomplete {
        reason,
        path: Some(path(&incomplete.path)),
        line: incomplete.position.map(|position| position.line),
        column: incomplete.position.map(|position| position.column),
        detail,
        first: first.map(|Position { line, column }| Place { line, column }),
        server: None,
    }
}

fn server(server: &ServerResult) -> Server<'_> {
    let severities = || server.findings.iter().map(|finding| finding.severity);
    let count = |severity| severities().filter(|&found| found == severity).count();
    Server {
        name: &server.name,
        score: Score {
            findings: server.findings.len(),
            high: count(Severity::High),
            medium: count(Severity::Medium),
            low: count(Severity::Low),
            highest: severities().max().map(Severity::name),
        },
        rules: (server.rules.iter())
            .map(|rule| Status {
                rule: rule.rule,
                status: if rule.status.is_ok() {
                    "evaluated"
                } else {
                    "not-evaluated"
                },
                reason: rule.status.err().map(|reason| match reason {
                    NotEvaluated::NoDefinitions => "no-definitions",
                    NotEvaluated::NoOtherServer => "no-other-server",
                    NotEvaluated::AuditOnly => "audit-only",
                }),
            })
            .collect(),
        findings: server.findings.iter().map(finding).collect(),
    }
}

fn finding(finding: &Finding) -> Found<'_> {
    Found {
        rule: finding.rule,
        check: finding.check.name,
        set: match finding.check.set {
            Set::Default => "default",
            Set::Audit => "audit",
        },
        severity: finding.severity.name(),
        tool: finding.tool.as_deref(),
        other_server: finding.other_server.as_deref(),
        evidence: &finding.evidence,
        fix: finding.fix,
        location: finding.location.as_ref().map(|location| Location {
            path: path(&location.path),
            line: location.position.line,
            column: location.position.column,
        }),
    }
}

/// A path as it was given, with forward slashes on every system (invariant 3).
fn path(path: &Path) -> String {
    path.to_string_lossy().replace(MAIN_SEPARATOR, "/")
}

/// Writes every character of a JSON text that is not printable ASCII, and every `#`, as a
/// `\u` escape, so that no hostile text can act where the report is written (invariant 4):
/// no escape sequence, bidi or invisible character for a terminal, and no `##[` log command
/// for a CI log. A JSON parser decodes each escape to the character it stands for.
///
/// Every such character is inside a string, since JSON's own syntax is printable ASCII,
/// and `serde_json` has already escaped the control characters there. The line feeds left
/// are those of the pretty layout.
fn ascii(json: &str) -> String {
    let mut text = String::with_capacity(json.len());
    for character in json.chars() {
        if matches!(character, ' '..='~' | '\n') && character != '#' {
            text.push(character);
        } else {
            for unit in character.encode_utf16(&mut [0; 2]) {
                // Writing to a `String` cannot fail.
                let _ = write!(text, "\\u{unit:04x}");
            }
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_printable_ascii_is_kept_and_everything_else_decodes_back() {
        let json = serde_json::to_string("a\u{7f}#\u{202E}\u{1F600}\t").expect("a string");

        let text = ascii(&json);

        assert_eq!(text, r#""a\u007f\u0023\u202e\ud83d\ude00\t""#);
        let decoded: String = serde_json::from_str(&text).expect("valid JSON");
        assert_eq!(decoded, "a\u{7f}#\u{202E}\u{1F600}\t");
    }
}
