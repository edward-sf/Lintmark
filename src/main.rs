#![forbid(unsafe_code)]

// Nothing calls the collector yet: the rule engine and the reporters are the first readers of
// the model. `expect` fails the lint check once every item is used, so these lines cannot go stale.
#[cfg_attr(not(test), expect(dead_code, reason = "no command reads a file yet"))]
mod collector;
#[cfg_attr(not(test), expect(dead_code, reason = "no command reads a file yet"))]
mod model;

use clap::Parser;

/// A security linter for MCP servers' tool definitions.
#[derive(Parser)]
#[command(version)]
struct Cli {}

fn main() {
    Cli::parse();
}
