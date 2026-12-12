#![forbid(unsafe_code)]

mod collector;
mod engine;
mod model;
// `expect` fails the lint check once every item is used, so this line cannot go stale.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "no rule is listed yet, and no report links a rule's page"
    )
)]
mod rules;
mod terminal;

use std::env;
use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use clap::{ArgAction, Parser};

/// A security linter for MCP servers' tool definitions.
#[derive(Parser)]
#[command(version)]
struct Cli {
    /// Scan the saved `tools/list` response in FILE as the tool definitions of the server
    /// called SERVER
    // shortcut: one input, and a path that is not UTF-8 is refused; take several, as
    // `OsString`, when a scan reads more than one input (#18).
    #[arg(long, num_args = 2, value_names = ["SERVER", "FILE"], required = true, action = ArgAction::Set)]
    tools_list: Vec<String>,

    /// Also run the audit set: checks that are worth reading and too noisy to fail a build on
    #[arg(long)]
    audit: bool,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let [server, file] = cli.tools_list.as_slice() else {
        unreachable!("clap gives `--tools-list` exactly two values");
    };
    let model = collector::read_tools_list(server, relative(Path::new(file)));
    let scan = engine::scan(rules::ALL, &model, cli.audit);
    let report = terminal::report(&scan, &model);
    let written = io::stdout().write_all(report.as_bytes());
    // An incomplete scan, or a report that could not be written, never exits as a success.
    // Which codes a scan exits with, and what findings do to them, is for `--fail-on` (#16).
    if scan.incomplete || written.is_err() {
        ExitCode::FAILURE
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
