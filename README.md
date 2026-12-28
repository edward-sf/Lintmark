# Lintmark

An MCP security linter: it checks the tool definitions of MCP servers before those servers are put in front of an agent.

> **Status:** early. `v0.1.0` scans a saved `tools/list` response for hidden instructions, one of the eight rules planned, and prints a terminal report. The rest of the capabilities below are planned for later releases, in the order [docs/ROADMAP.md](docs/ROADMAP.md) gives.

## Install

### From a release

Each [release](https://github.com/edward-sf/Lintmark/releases) has an archive for each platform, a SHA-256 checksum for each archive, and a GitHub attestation that records which workflow run built it.

| Platform | Archive |
| :--- | :--- |
| Linux, x86-64 (statically linked) | `lintmark-x86_64-unknown-linux-musl.tar.xz` |
| Linux, ARM64 (statically linked) | `lintmark-aarch64-unknown-linux-musl.tar.xz` |
| macOS, Apple silicon | `lintmark-aarch64-apple-darwin.tar.xz` |
| macOS, Intel | `lintmark-x86_64-apple-darwin.tar.xz` |
| Windows, x86-64 | `lintmark-x86_64-pc-windows-msvc.zip` |
| Windows, ARM64 | `lintmark-aarch64-pc-windows-msvc.zip` |

For example, on x86-64 Linux with the [GitHub CLI](https://cli.github.com/), download the archive and its checksum, check both the checksum and the attestation, and unpack it:

```bash
gh release download v0.1.0 --repo edward-sf/Lintmark --pattern 'lintmark-x86_64-unknown-linux-musl.tar.xz*'
sha256sum -c lintmark-x86_64-unknown-linux-musl.tar.xz.sha256
gh attestation verify lintmark-x86_64-unknown-linux-musl.tar.xz --repo edward-sf/Lintmark
tar -xJf lintmark-x86_64-unknown-linux-musl.tar.xz
```

Then move `lintmark-x86_64-unknown-linux-musl/lintmark` to a directory on your `PATH`. On macOS, the checksum check also warns that one line is improperly formatted, because the checksum file ends with a blank line; the line that ends in `OK` is the result. Where `sha256sum` is missing, use `shasum -a 256 -c`.

### From crates.io

With a Rust toolchain from [rustup](https://rustup.rs/), build and install the same version from source:

```bash
cargo install lintmark --locked
```

## Usage

Save a server's response to `tools/list`, either the whole JSON-RPC message or its `result`, and scan it under the server's name:

```bash
lintmark --tools-list my-server tools.json
```

In `v0.1.0`, Lintmark:

- reads the file and nothing else: it starts no process and opens no connection;
- runs one rule, [R001, hidden instructions](docs/rules/R001.md), with the checks of its default set, and with its audit set as well when given `--audit`;
- prints each finding with its rule, its check, the quoted evidence, a fix and its line and column, and says for each server which rules were evaluated and which were not, with the reason;
- prints the text of a description escaped, so that a description cannot send an escape sequence to the terminal;
- exits with 1 when the scan is incomplete, for example when the file is not valid JSON or the list was cut short, and says so in the report. Otherwise it exits with 0, whatever it found.

### Comparing servers

From `v0.2.0`, repeat `--tools-list` with a distinct name for each server. [R002, cross-tool shadowing](docs/rules/R002.md), checks whether a description on one server names another server's tool or claims priority over its tools.

```bash
lintmark --tools-list digest digest.json --tools-list mail mail.json --fail-on high
```

Each finding names both servers. If only one server supplied definitions, the report explains why R002 was not evaluated.

### JSON

`--format json` writes the same report as JSON for a program to read, with the same exit code. For the same input it writes the same bytes on every system. The format is in [docs/json-report.md](docs/json-report.md).

### Exit codes

From `v0.2.0`, `--fail-on <low|medium|high>` makes a scan fail on a finding of that severity or a more serious one. A finding of the audit set counts only when `--audit` asked for it. The exit code is the same whatever the output format:

| Code | Meaning |
| :--- | :--- |
| 0 | The scan is complete, and no reported finding meets `--fail-on`. Without `--fail-on`, a complete scan exits 0 whatever it found. |
| 1 | The scan is complete, and a reported finding meets `--fail-on`. |
| 2 | The command line is not valid, and nothing was scanned. |
| 3 | The scan is incomplete: an input could not be read or parsed, a list was cut short, no rule was evaluated for a server, or the report could not be written. This code outranks 1, so a scan that did not finish is never read as a pass or as an ordinary failure. |

In `v0.1.0`, an incomplete scan exited with 1 and there was no `--fail-on`. These codes are recorded by a snapshot test and, from `v1.0.0`, change only in a major version.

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

This is what `v1.0.0` will do. `v0.1.0` has the first rule, hidden instructions, the two sets of checks and the terminal report; the rest does not exist yet.

- **Eight rules with stable ids:** hidden instructions, cross-tool shadowing, definition drift, over-broad capability, weak input schemas, sensitive parameters, launch and transport hygiene, and metadata quality.
- **Static by default:** a scan of a config, a saved `tools/list` response or a pin file will start no process and open no connection. A live scan of a server will happen only when asked for.
- **A pin file:** `lintmark.lock` will record each approved tool's whole definition in the repository. A re-pin will be reviewed as a diff, and a scan will say which field of which tool changed.
- **Two sets of checks:** a default set that a build can fail on, holding only checks measured to be wrong fewer than one time in ten on real servers, and an audit set for reviewing one untrusted server by hand.
- **Three outputs:** a terminal report, JSON, and SARIF 2.1.0 for GitHub code scanning. Every report will say which rules ran and which did not.
- **A CI contract:** `--fail-on <severity>` sets the exit code, and an incomplete scan has a code of its own, so that a scan that did not run is never read as clean.
- **A GitHub Action** that will run a chosen version, upload the SARIF file and then fail the job.
- **A documentation page for every rule,** with the measured false-positive rate of each of its checks.

## Tech Stack

Rust, as one binary with the rules compiled in. `jsonc-parser` reads input files; `regex` and `unicode-normalization` analyse text; `clap` provides the command line. `rmcp` on `tokio` will collect from live servers, behind a Cargo feature, and `serde` writes JSON and will write SARIF. Releases are built with `cargo-dist` and published to GitHub Releases and crates.io. The reasons are in [ADR-0001](docs/adr/0001-rust-single-binary-linter.md).

## Documentation

- [Product specification](docs/PRODUCT.md)
- [Roadmap to `v1.0.0`](docs/ROADMAP.md)
- [Stack decision, ADR-0001](docs/adr/0001-rust-single-binary-linter.md)
- [Agent guide](AGENTS.md)
- [Contributing](CONTRIBUTING.md) and [security policy](SECURITY.md)

## License

Licensed under either of the [Apache License, Version 2.0](LICENSE.Apache-2.0) or the [MIT license](LICENSE.MIT), at your option (`MIT OR Apache-2.0`). See [LICENSE](LICENSE).
