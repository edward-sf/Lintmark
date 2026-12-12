# Lintmark

An MCP security linter: it checks the tool definitions of MCP servers before those servers are put in front of an agent.

> **Status:** pre-release. `v0.1.0` is in progress, the binary only prints its version and help so far, and none of the capabilities below is available. The plan is in [docs/ROADMAP.md](docs/ROADMAP.md).

## Why Lintmark?

Agents treat a tool's description as trusted instructions, and nothing checks that text before it reaches the model. A server can hide instructions in a description, take a raw shell command as a parameter, or change a tool after a user approved it, and the person who approved it is never told.

Lintmark is for the people who approve, publish or run MCP servers: security and platform engineers reviewing a server, server authors checking each release, and teams that need to know when an approved server has changed. It uses fixed rules that run on the user's own machine or CI runner, with no key and no network.

## Architecture

```mermaid
flowchart LR
    Config["Config file"] --> Collector
    Manifest["Saved tools/list"] --> Collector
    Lock[("lintmark.lock")] --> Collector
    Live["Live server"] -. "only when asked" .-> Collector
    Collector --> Model["Normalized model"]
    Model --> Engine["Rule engine"]
    Engine --> Reporters["Reporters"]
    Reporters --> Out["Terminal, JSON, SARIF<br/>and an exit code"]
```

Lintmark is one binary with a one-way pipeline. Only the collector reads files, starts processes or opens connections; the rule engine and the reporters see only the model it builds. The components and the data model are in [docs/PRODUCT.md](docs/PRODUCT.md).

## Core Capabilities (`v1.0.0` Scope)

None of these exists yet. This is what `v1.0.0` will do.

- **Eight rules with stable ids:** hidden instructions, cross-tool shadowing, definition drift, over-broad capability, weak input schemas, sensitive parameters, launch and transport hygiene, and metadata quality.
- **Static by default:** a scan of a config, a saved `tools/list` response or a pin file will start no process and open no connection. A live scan of a server will happen only when asked for.
- **A pin file:** `lintmark.lock` will record each approved tool's whole definition in the repository. A re-pin will be reviewed as a diff, and a scan will say which field of which tool changed.
- **Two sets of checks:** a default set that a build can fail on, holding only checks measured to be wrong fewer than one time in ten on real servers, and an audit set for reviewing one untrusted server by hand.
- **Three outputs:** a terminal report, JSON, and SARIF 2.1.0 for GitHub code scanning. Every report will say which rules ran and which did not.
- **A CI contract:** `--fail-on <severity>` will set the exit code, and an incomplete scan will have a code of its own, so that a scan that did not run is never read as clean.
- **A GitHub Action** that will run a chosen version, upload the SARIF file and then fail the job.
- **A documentation page for every rule,** with the measured false-positive rate of each of its checks.

## Tech Stack

Rust, as one binary with the rules compiled in. `rmcp` on `tokio` will collect from live servers, behind a Cargo feature; `jsonc-parser` will read input files; `regex` and `unicode-normalization` will analyse text; `clap` will provide the command line; `serde` will write JSON and SARIF. Releases will be built with `cargo-dist` and published to GitHub Releases and crates.io. The reasons are in [ADR-0001](docs/adr/0001-rust-single-binary-linter.md).

## Documentation

- [Product specification](docs/PRODUCT.md)
- [Roadmap to `v1.0.0`](docs/ROADMAP.md)
- [Stack decision, ADR-0001](docs/adr/0001-rust-single-binary-linter.md)
- [Agent guide](AGENTS.md)
- [Contributing](CONTRIBUTING.md) and [security policy](SECURITY.md)

## License

Licensed under either of the [Apache License, Version 2.0](LICENSE.Apache-2.0) or the [MIT license](LICENSE.MIT), at your option (`MIT OR Apache-2.0`). See [LICENSE](LICENSE).
