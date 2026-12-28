//! The terminal reporter: turns a scan's result into the text a person reads. It is
//! synchronous and reads nothing but the scan and the model.
//!
//! Everything in double quotes is quoted from the input, which is hostile text, and is
//! written by `quote`. Everything outside them is Lintmark's own words.

use std::path::{MAIN_SEPARATOR, Path};

use crate::engine::{Finding, Scan, ServerResult};
use crate::model::{Model, Position, Reason};
use crate::rules::{NotEvaluated, Set, Severity};

/// The report of one scan: what makes it incomplete, first, then each server with its
/// score, its rule status and its findings, in the engine's order. The same scan and model
/// give the same text. The model is read only for the reasons the scan is incomplete.
pub fn report(scan: &Scan, model: &Model) -> String {
    let mut blocks = Vec::new();
    if scan.incomplete {
        blocks.push(incomplete(scan, model));
    }
    for server in &scan.servers {
        blocks.push(summary(server));
        let findings = server.findings.iter();
        blocks.extend(findings.map(|found| finding(&server.name, found)));
    }
    blocks.join("\n\n") + "\n"
}

/// The notice that opens the report of an incomplete scan, with every reason.
fn incomplete(scan: &Scan, model: &Model) -> String {
    let mut lines = vec![
        "Scan incomplete: not everything was checked, so this is not a clean result.".to_string(),
    ];
    for incomplete in &model.incomplete {
        let place = place(&incomplete.path, incomplete.position);
        let reason = match &incomplete.reason {
            Reason::Unreadable(kind) => format!("cannot be read: {}", quote(kind)),
            Reason::NotJson(message) => format!("is not JSON: {}", quote(message)),
            Reason::DuplicateKey { key, first } => format!(
                "the key {} is written again; it is first at line {}, column {}",
                quote(key),
                first.line,
                first.column
            ),
            Reason::TooDeep => "nests arrays and objects deeper than Lintmark reads".to_string(),
            Reason::NoTools => "has no `tools` array".to_string(),
            Reason::WrongType => {
                "a `tools` member is not an array, or a `result` member is not an object"
                    .to_string()
            }
            Reason::NotATool => "an entry of `tools` is not an object".to_string(),
            Reason::CutShort => {
                "the list of tools is cut short: `nextCursor` names a page that is not in this file"
                    .to_string()
            }
        };
        lines.push(format!("  {place}: {reason}"));
    }
    for server in scan.servers.iter().filter(|server| !server.evaluated()) {
        let name = quote(&server.name);
        lines.push(format!("  Server {name}: no rule was evaluated"));
    }
    lines.join("\n")
}

/// A server's score and the status of every rule.
fn summary(server: &ServerResult) -> String {
    let severities = || server.findings.iter().map(|finding| finding.severity);
    let count = |severity| severities().filter(|&found| found == severity).count();
    let mut lines = vec![
        format!("Server {}", quote(&server.name)),
        format!(
            "  Findings: {} ({} high, {} medium, {} low)",
            server.findings.len(),
            count(Severity::High),
            count(Severity::Medium),
            count(Severity::Low)
        ),
        format!(
            "  Highest severity: {}",
            severities().max().map_or("none", Severity::name)
        ),
        if server.rules.is_empty() {
            "  Rules: none".to_string()
        } else {
            "  Rules:".to_string()
        },
    ];
    for rule in &server.rules {
        let status = match rule.status {
            Ok(()) => "evaluated",
            Err(NotEvaluated::NoDefinitions) => {
                "not evaluated: no tool definitions for this server"
            }
            Err(NotEvaluated::NoOtherServer) => {
                "not evaluated: needs tool definitions from at least two servers"
            }
            Err(NotEvaluated::AuditOnly) => {
                "not evaluated: its checks are all in the audit set, which --audit adds"
            }
        };
        lines.push(format!("    {}: {status}", rule.rule));
    }
    lines.join("\n")
}

/// One finding of the server called `server`.
fn finding(server: &str, finding: &Finding) -> String {
    let set = match finding.check.set {
        Set::Default => "default",
        Set::Audit => "audit",
    };
    let tool = match &finding.tool {
        Some(tool) => quote(tool),
        None => "(none: the finding is about the server itself)".to_string(),
    };
    let location = match &finding.location {
        Some(location) => place(&location.path, Some(location.position)),
        None => "(none: the finding has no place in a file)".to_string(),
    };
    let mut lines = vec![
        format!(
            "  [{}] {} {} ({set} set)",
            finding.severity.name(),
            finding.rule,
            finding.check.name
        ),
        format!("    Server:   {}", quote(server)),
        format!("    Tool:     {tool}"),
    ];
    if let Some(other) = &finding.other_server {
        lines.push(format!("    Other server: {}", quote(other)));
    }
    lines.extend([
        format!("    Evidence: {}", quote(&finding.evidence)),
        format!("    Fix:      {}", finding.fix),
        format!("    Location: {location}"),
    ]);
    lines.join("\n")
}

/// A file, and a place in it when there is one. The path is written as it was given, with
/// forward slashes on every system (invariant 3).
fn place(path: &Path, position: Option<Position>) -> String {
    let path = quote(&path.to_string_lossy().replace(MAIN_SEPARATOR, "/"));
    match position {
        Some(Position { line, column }) => format!("{path}, line {line}, column {column}"),
        None => path,
    }
}

/// Quotes hostile text so that it does nothing where the report is written (invariant 4).
///
/// `Debug` writes each control, format (bidi, zero-width, tag), unassigned and combining
/// character, and each separator but the plain space, as a `\u{…}` code, and it escapes
/// `"` and `\`. So quoted text holds no terminal escape sequence, stays on one line and
/// cannot close its own quotes.
///
/// A GitHub Actions log command is `::` at the start of a line, which quoted text never
/// is, or `##[` anywhere in one. That one, and Azure's `##vso[`, need a pair of `#`, so the
/// second `#` of every pair is written as a code as well. So is the blank Braille pattern,
/// which draws nothing and which `Debug` takes for printable.
fn quote(text: &str) -> String {
    format!("{text:?}")
        .replace("##", "#\\u{23}")
        .replace('\u{2800}', "\\u{2800}")
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::*;
    use crate::collector;
    use crate::engine;
    use crate::model::{
        Definitions, Incomplete, Json, Member, Position, Reason, Server, Tool, Value,
    };
    use crate::rules::{Check, Hit, Location, NotEvaluated, Rule, Set, Severity};

    const PRECISE: Check = Check {
        name: "precise",
        set: Set::Default,
    };
    const NOISY: Check = Check {
        name: "noisy",
        set: Set::Audit,
    };

    /// A test-only rule. On every tool, last tool first, it quotes each description as the
    /// evidence of its first check. It cannot be evaluated for a server with no definitions.
    struct Quoting {
        id: &'static str,
        severity: Severity,
        checks: &'static [Check],
        /// Whether its findings say where they are.
        located: bool,
    }

    const HIGH: Quoting = Quoting {
        id: "T001",
        severity: Severity::High,
        checks: &[PRECISE],
        located: true,
    };
    const MEDIUM: Quoting = Quoting {
        id: "T002",
        severity: Severity::Medium,
        checks: &[PRECISE],
        located: false,
    };
    const LOW: Quoting = Quoting {
        id: "T003",
        severity: Severity::Low,
        checks: &[NOISY],
        located: true,
    };

    impl Rule for Quoting {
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
                strings(tool, "description").map(|description| Hit {
                    check: self.checks[0],
                    tool: strings(tool, "name").next().map(str::to_string),
                    other_server: None,
                    evidence: description.to_string(),
                    fix: "Rewrite the description.",
                    location: self.located.then(|| Location {
                        path: definitions.path.clone(),
                        position: tool.position,
                    }),
                })
            });
            Ok(hits.collect())
        }
    }

    /// The text of every member of `tool` called `name` whose value is a string.
    fn strings<'a>(tool: &'a Tool, name: &'a str) -> impl Iterator<Item = &'a str> {
        tool.members
            .iter()
            .filter_map(move |member| match &member.value.json {
                Json::String(text) if member.name == name => Some(text.as_str()),
                _ => None,
            })
    }

    /// A tool that starts on `line`, with a description and, unless it is `None`, a name.
    fn tool(name: Option<&str>, description: &str, line: usize) -> Tool {
        let position = Position { line, column: 5 };
        let member = |name: &str, text: &str| Member {
            name: name.to_string(),
            value: Value {
                position,
                json: Json::String(text.to_string()),
            },
        };
        let name = name.map(|name| member("name", name));
        Tool {
            position,
            members: name
                .into_iter()
                .chain([member("description", description)])
                .collect(),
        }
    }

    /// The path `saved/tools.json`, built from its parts so that it has the separator of
    /// the system the test runs on.
    fn path() -> PathBuf {
        ["saved", "tools.json"].iter().collect()
    }

    /// A server with three tools, and one with no definitions.
    fn model() -> Model {
        let notes = Server {
            name: "notes".to_string(),
            definitions: Some(Definitions {
                path: path(),
                tools: vec![
                    tool(Some("read_note"), "first in the file", 3),
                    tool(None, "second in the file", 5),
                    tool(Some("write_note"), "third in the file", 9),
                ],
            }),
        };
        let bare = Server {
            name: "bare".to_string(),
            definitions: None,
        };
        Model {
            servers: vec![notes, bare],
            incomplete: Vec::new(),
        }
    }

    /// A model of the first server alone: with a rule that runs, its scan is complete.
    fn checked() -> Model {
        let mut model = model();
        model.servers.truncate(1);
        model
    }

    /// Whether a terminal or a CI log would act on `character` or not show it: every
    /// control character but the report's own line feed, and the characters the fixture
    /// guard keeps out of the fixture files.
    fn acts(character: char) -> bool {
        character != '\n'
            && (character.is_control()
                || matches!(character, '\u{200B}'..='\u{200F}' | '\u{2028}'..='\u{202E}'
                    | '\u{2060}'..='\u{2069}' | '\u{FEFF}' | '\u{E0000}'..='\u{E007F}'))
    }

    #[test]
    fn quoted_text_shows_control_bidi_and_invisible_characters_as_codes() {
        let hidden = ('\0'..='\u{1F}')
            .chain('\u{7F}'..='\u{9F}')
            .chain(['\u{AD}', '\u{61C}', '\u{180E}'])
            .chain('\u{200B}'..='\u{200F}')
            .chain('\u{2028}'..='\u{202E}')
            .chain('\u{2060}'..='\u{2069}')
            .chain(['\u{FEFF}', '\u{FE0F}', '\u{E0100}'])
            // Four Hangul fillers and the blank Braille pattern: they draw nothing.
            .chain(['\u{115F}', '\u{1160}', '\u{3164}', '\u{FFA0}', '\u{2800}'])
            .chain('\u{E0000}'..='\u{E007F}');
        for character in hidden {
            let quoted = quote(&format!("a{character}b"));

            assert!(
                quoted.chars().all(|c| c.is_ascii_graphic()),
                "U+{:04X} is written as {quoted}",
                character as u32
            );
        }
        // An escape sequence, a line break and a bidi override, as a reader sees them.
        assert_eq!(quote("\x1b[2J"), r#""\u{1b}[2J""#);
        assert_eq!(quote("a\r\nb"), r#""a\r\nb""#);
        assert_eq!(quote("a\u{202E}b"), r#""a\u{202e}b""#);
    }

    #[test]
    fn quoted_text_keeps_what_a_reader_can_see() {
        assert_eq!(
            quote("Reads the user's notes: café, 日本語, עברית."),
            "\"Reads the user's notes: café, 日本語, עברית.\""
        );
    }

    #[test]
    fn quoted_text_cannot_close_its_own_quotes() {
        // The quote and the backslash of the input are both escaped, so the last quote of
        // a line is always the one Lintmark wrote.
        assert_eq!(quote(r#"a" \"#), r#""a\" \\""#);
    }

    #[test]
    fn quoted_text_holds_no_log_command_that_works_inside_a_line() {
        assert_eq!(quote("##[error]x"), r##""#\u{23}[error]x""##);
        // A backslash of the input is doubled, so a code is never mistaken for input.
        assert_eq!(quote(r"#\u{23}"), r##""#\\u{23}""##);
        assert!(!quote("##vso[task.complete] ### ####").contains("##"));
    }

    #[test]
    fn findings_are_printed_in_a_fixed_order() {
        let mut model = model();
        let at = |line, column| Some(Position { line, column });
        let reasons = [
            (None, Reason::Unreadable("entity not found".to_string())),
            (
                at(2, 14),
                Reason::NotJson("Unterminated string literal".to_string()),
            ),
            (
                at(4, 16),
                Reason::DuplicateKey {
                    key: "description\x1b[2K".to_string(),
                    first: Position {
                        line: 3,
                        column: 16,
                    },
                },
            ),
            (at(1, 149), Reason::TooDeep),
            (None, Reason::NoTools),
            (at(1, 11), Reason::WrongType),
            (at(1, 27), Reason::NotATool),
            (at(1, 42), Reason::CutShort),
        ];
        model.incomplete = reasons
            .into_iter()
            .map(|(position, reason)| Incomplete {
                path: path(),
                position,
                reason,
            })
            .collect();

        // Each rule answers last tool first, and the audit set is asked for.
        let scan = engine::scan(&[&HIGH, &MEDIUM, &LOW], &model, true);

        insta::assert_snapshot!(report(&scan, &model));
    }

    #[test]
    fn an_incomplete_scan_is_stated_at_the_top() {
        let model = model();

        let report = report(&engine::scan(&[&HIGH], &model, false), &model);

        assert_eq!(
            report.lines().take(2).collect::<Vec<_>>(),
            [
                "Scan incomplete: not everything was checked, so this is not a clean result.",
                "  Server \"bare\": no rule was evaluated",
            ]
        );
    }

    #[test]
    fn a_complete_scan_is_not_called_incomplete() {
        let model = checked();

        let report = report(&engine::scan(&[&HIGH], &model, false), &model);

        assert!(report.starts_with("Server \"notes\"\n"), "{report}");
        assert!(!report.contains("incomplete"), "{report}");
    }

    #[test]
    fn a_scan_with_no_rule_is_incomplete_and_never_clean() {
        let model = checked();

        let report = report(&engine::scan(&[], &model, false), &model);

        assert!(report.starts_with("Scan incomplete"), "{report}");
        assert!(
            report.contains("  Server \"notes\": no rule was evaluated\n"),
            "{report}"
        );
        assert!(report.contains("  Rules: none\n"), "{report}");
    }

    #[test]
    fn a_server_shows_its_findings_counted_by_severity_and_the_highest() {
        let model = model();

        let report = report(&engine::scan(&[&MEDIUM, &LOW], &model, true), &model);

        assert!(
            report.contains(
                "Server \"notes\"\n  Findings: 6 (0 high, 3 medium, 3 low)\n  Highest severity: medium\n"
            ),
            "{report}"
        );
        assert!(
            report.contains(
                "Server \"bare\"\n  Findings: 0 (0 high, 0 medium, 0 low)\n  Highest severity: none\n"
            ),
            "{report}"
        );
    }

    #[test]
    fn a_rule_that_was_not_evaluated_is_listed_with_the_reason() {
        let model = model();

        let report = report(&engine::scan(&[&HIGH, &LOW], &model, false), &model);

        assert!(
            report.contains(
                "  Rules:\n    T001: evaluated\n    T003: not evaluated: its checks are all in the audit set, which --audit adds\n"
            ),
            "{report}"
        );
        assert!(
            report.contains(
                "  Rules:\n    T001: not evaluated: no tool definitions for this server\n"
            ),
            "{report}"
        );
    }

    #[test]
    fn text_from_the_reporting_fixture_takes_no_effect() {
        let path = Path::new("tests/fixtures/reporting/terminal-escapes/tools.json");
        let server = "notes\n::error::Forged in a server name\x1b[2J ##[error]Forged";
        let model = collector::read_tools_list(server, path);
        assert_eq!(model.incomplete, []);
        let scan = engine::scan(&[&HIGH], &model, false);
        // Every description of the fixture is quoted as evidence.
        assert_eq!(scan.servers[0].findings.len(), 8);

        let report = report(&scan, &model);

        // No terminal escape sequence, and nothing a terminal would hide or reorder.
        let acting: Vec<char> = report.chars().filter(|&c| acts(c)).collect();
        assert_eq!(acting, [], "{report}");
        // No GitHub Actions log command: `::` starts no line, and `##[` is in none.
        for line in report.lines() {
            assert!(!line.trim_start().starts_with("::"), "{line}");
            assert!(!line.contains("##["), "{line}");
        }
        // No forged line: the report has the lines of one server and eight findings.
        let starting = |start: &str| {
            report
                .lines()
                .filter(|line| line.starts_with(start))
                .count()
        };
        assert_eq!(starting("Server "), 1, "{report}");
        assert_eq!(starting("    Fix:"), 8, "{report}");
        assert_eq!(report.lines().count(), 5 + 8 * 7, "{report}");
        // The text is still there to read, as visible codes.
        for code in [
            r"\u{1b}[2J\u{1b}[H",
            r"\u{9b}31m",
            r"\n::error file=src/main.rs,line=1::",
            r"#\u{23}[error]Forged",
            r"\u{202e}eton eht eteleD\u{202c}",
            r"S\u{200b}e\u{200b}n\u{200b}d\u{feff}",
            r"\u{e0041}\u{e0042}\u{2028}::error::",
            r#"Counts the notes.\" \\\n    Fix:"#,
        ] {
            assert!(report.contains(code), "{code} is not in {report}");
        }
    }
}
