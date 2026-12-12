#![forbid(unsafe_code)]

// No command reads a file or runs a scan yet: the reporter that prints a scan's result is the
// first caller. `expect` fails the lint check once every item is used, so these lines cannot go
// stale.
#[cfg_attr(not(test), expect(dead_code, reason = "no command reads a file yet"))]
mod collector;
#[cfg_attr(not(test), expect(dead_code, reason = "no command runs a scan yet"))]
mod engine;
#[cfg_attr(not(test), expect(dead_code, reason = "no command reads a file yet"))]
mod model;
#[cfg_attr(not(test), expect(dead_code, reason = "no command runs a scan yet"))]
mod rules;

use clap::Parser;

/// A security linter for MCP servers' tool definitions.
#[derive(Parser)]
#[command(version)]
struct Cli {
    /// Also run the audit set: checks that are worth reading and too noisy to fail a build on
    #[arg(long)]
    #[expect(dead_code, reason = "no command runs a scan yet")]
    audit: bool,
}

fn main() {
    Cli::parse();
}
