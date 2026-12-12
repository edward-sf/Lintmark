#![forbid(unsafe_code)]

use clap::Parser;

/// A security linter for MCP servers' tool definitions.
#[derive(Parser)]
#[command(version)]
struct Cli {}

fn main() {
    Cli::parse();
}
