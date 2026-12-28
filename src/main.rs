#![forbid(unsafe_code)]

mod collector;
#[cfg(test)]
mod corpus;
mod engine;
mod json;
mod model;
// `expect` fails the lint check once every item is used, so this line cannot go stale.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "no report links a rule's page yet")
)]
mod rules;
mod terminal;

use std::collections::BTreeSet;
use std::env;
use std::ffi::OsString;
use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use clap::{CommandFactory, Parser, error::ErrorKind};

/// A security linter for MCP servers' tool definitions.
#[derive(Parser)]
#[command(version)]
struct Cli {
    /// Scan the saved `tools/list` response in FILE as the tool definitions of the server
    /// called SERVER. Repeat for each server to compare their tools
    #[arg(long, num_args = 2, value_names = ["SERVER", "FILE"], required = true)]
    tools_list: Vec<OsString>,

    /// Also run the audit set: checks that are worth reading and too noisy to fail a build on
    #[arg(long)]
    audit: bool,

    /// Exit with 1 when a reported finding is of SEVERITY or more serious
    #[arg(long, value_name = "SEVERITY")]
    fail_on: Option<rules::Severity>,

    /// How to write the report
    #[arg(long, value_enum, default_value_t = Format::Terminal)]
    format: Format,
}

#[derive(Clone, Copy, clap::ValueEnum)]
enum Format {
    /// Text for a person to read
    Terminal,
    /// JSON for a program to read, as `docs/json-report.md` describes it
    Json,
}

/// The exit code of a scan that reported a finding at or above `--fail-on`. A scan that is
/// complete and meets no threshold exits with 0, and clap exits with 2 on a usage error.
/// Exit codes are frozen (invariant 5).
const FINDINGS: u8 = 1;
/// The exit code of an incomplete scan, which outranks `FINDINGS` (invariant 2).
const INCOMPLETE: u8 = 3;

fn main() -> ExitCode {
    let cli = Cli::parse();
    let mut names = BTreeSet::new();
    let mut inputs = Vec::new();
    // Clap requires exactly two values per occurrence. Check every name before reading.
    for [server, file] in cli.tools_list.as_chunks::<2>().0 {
        let Some(name) = server
            .to_str()
            .filter(|s| !s.trim().is_empty() && names.insert(*s))
        else {
            Cli::command()
                .error(
                    ErrorKind::InvalidValue,
                    "each --tools-list needs a distinct, nonblank UTF-8 server name",
                )
                .exit();
        };
        inputs.push((name, relative(Path::new(file))));
    }
    let mut model = model::Model::default();
    for (name, path) in inputs {
        model.append(collector::read_tools_list(name, path));
    }
    let scan = engine::scan(rules::ALL, &model, cli.audit);
    let report = match cli.format {
        Format::Terminal => terminal::report(&scan, &model),
        Format::Json => json::report(&scan, &model),
    };
    let written = io::stdout().write_all(report.as_bytes());
    // The audit set's findings are in the scan only when `--audit` asked for them.
    let failed = cli.fail_on.is_some_and(|threshold| {
        (scan.servers.iter().flat_map(|server| &server.findings))
            .any(|finding| finding.severity >= threshold)
    });
    // A report that could not be written leaves the scan unread, as an incomplete one does.
    if scan.incomplete || written.is_err() {
        ExitCode::from(INCOMPLETE)
    } else if failed {
        ExitCode::from(FINDINGS)
    } else {
        ExitCode::SUCCESS
    }
}

/// The path of a file from the working directory, when it is given as an absolute path
/// under it: a report has no absolute path (invariant 3).
// shortcut: a file outside the working directory keeps the path it was given, since no
// path from the working directory names it on every machine.
fn relative(path: &Path) -> &Path {
    env::current_dir()
        .ok()
        .and_then(|directory| path.strip_prefix(directory).ok())
        // What is left of the working directory itself is empty, which names nothing.
        .map(|rest| {
            if rest.as_os_str().is_empty() {
                Path::new(".")
            } else {
                rest
            }
        })
        .unwrap_or(path)
}
