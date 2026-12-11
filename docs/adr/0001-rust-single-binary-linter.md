# ADR-0001: A single Rust binary with compiled-in rules

- **Status:** Proposed
- **Date:** 2026-12-11
- **Decision makers:** `edward-sf` (owner)

## Context

Lintmark audits MCP servers' tool definitions before the servers are connected to an agent. This record chooses the stack it is built on.

### What the brief proposed

The owner's brief described "a Rust CLI and GitHub Action" and gave this stack:

| Layer | Proposal | The brief's reason |
| :--- | :--- | :--- |
| Language | Rust | "Single static binary, fast, fits your Rust portfolio" |
| MCP client | Official Rust SDK (`rmcp`), stdio and streamable HTTP | "Speaks the real protocol for live mode; confirm maturity in week 1" |
| Inputs | `.mcp.json`, Claude Desktop config, raw `tools/list` JSON, or a live server | "Covers how people actually configure servers" |
| Rules | One Rust trait; each rule has an id, severity, docs link and fixture tests | "Easy to add rules and to explain findings" |
| Text analysis | `regex`, Unicode property checks for invisible and bidi characters | "Deterministic, no model needed" |
| CLI | `clap`, `serde` | "Standard" |
| Releases | `cargo-dist` for cross-platform binaries; crates.io | "Free and automated" |
| GitHub Action | Composite action that downloads the release binary and uploads SARIF | "Runs on the user's runner, so nothing for you to host" |

### Constraints

**Fixed by the owner:**

- It costs nothing to run: no hosted service and no model calls. It runs on its users' machines and CI runners.
- Rules are deterministic and explainable, and every finding cites its rule, the evidence and a fix.
- It works offline against a config or manifest, and live against stdio and HTTP servers, with static mode the default.
- It fits CI: a severity threshold sets the exit code, and SARIF 2.1.0 goes to GitHub code scanning.
- Rule ids are stable.
- If the language is Rust, Lintmark is on crates.io by `v1.0.0`.

**Open:** when asked which parts of the stack table were decided, the owner answered "Everything open". Every row above, Rust included, was a proposal for the research to test.

### Peers reviewed

Four production MCP scanners, and one linter from a neighbouring domain that has the product shape the constraints fix. Sources were opened on 2026-12-11.

| Peer | Link | Stack | What it tells us |
| :--- | :--- | :--- | :--- |
| Snyk Agent Scan (formerly mcp-scan) | [snyk/agent-scan](https://github.com/snyk/agent-scan) | Python, official Python MCP SDK, hosted analysis API | The reference scanner needs a vendor token and sends descriptions off the machine; an offline scan is "not on the roadmap" ([issue 378](https://github.com/snyk/agent-scan/issues/378)). It dropped its local pin state and warns that its finding names and JSON may change between releases. It added standalone binaries to a Python package. |
| Cisco MCP Scanner | [cisco-ai-defense/mcp-scanner](https://github.com/cisco-ai-defense/mcp-scanner) | Python, official Python MCP SDK, YARA, LiteLLM | It has an offline mode over saved `tools/list` JSON and recommends it for CI. Its regex heuristics flag forceful but harmless descriptions ([issue 235](https://github.com/cisco-ai-defense/mcp-scanner/issues/235), [issue 237](https://github.com/cisco-ai-defense/mcp-scanner/issues/237)). |
| Ramparts | [highflame-ai/ramparts](https://github.com/highflame-ai/ramparts) | Rust, `rmcp`, `clap`, `serde`, `regex`, `unicode-normalization`, `yara-x` | Rust and `rmcp` already do this job in production, with SARIF, drift detection and a CI gate. Rule files shipped outside the binary once produced an install that found nothing and reported clean ([issue 150](https://github.com/highflame-ai/ramparts/issues/150)). It has no committed lockfile ([issue 97](https://github.com/highflame-ai/ramparts/issues/97)) and no Action. |
| Tencent A.I.G MCP Scan | [Tencent/AI-Infra-Guard](https://github.com/Tencent/AI-Infra-Guard/blob/main/mcp-scan/README.md) | Python scanner driven by an LLM; Go platform | SARIF 2.1.0 is its default output, with every rule declared even when nothing is found and `partialFingerprints` on each result. Every scan takes a model key. |
| zizmor (GitHub Actions linter) | [zizmorcore/zizmor](https://github.com/zizmorcore/zizmor) | Rust, `clap`, `serde`, `regex`, its own SARIF crate, `insta` | How a deterministic, offline security linter is shipped: a composite Action that uploads SARIF, a page per audit, ignores by comment or config, release binaries from a hand-written matrix, and exit 0 in SARIF mode so the upload is not treated as a failure. |

The official MCP Inspector, which the brief names as an overlap, was opened and set aside: it is a tool for inspecting servers and has no security rules ([README](https://github.com/modelcontextprotocol/inspector/blob/main/README.md)).

### Problems found in the brief's proposal

The research confirmed the language and most of the libraries. It found seven problems, none of which overturns the proposal.

1. **The differentiator is narrower than the brief says.** The brief lists SARIF, a pin file for drift and deterministic offline rules as what sets Lintmark apart. Ramparts has SARIF 2.1.0, drift detection against a stored baseline and a CI gate, in Rust. What no peer has is the combination: no key and no network at all, a pin file committed to the repository, stable rule ids with a page each, and an Action.
2. **Checking for invisible characters is not enough.** Ramparts runs every rule again over a normalized view (NFKC folding, invisible characters stripped) because a keyword can be split by zero-width characters or spelled in look-alike letters.
3. **One hash per server cannot say what changed.** The brief's pin file records "a hash of each server's tool definitions". A user reports that Agent Scan's pinning hashed only the description, and that an alert which says only "something changed" is too noisy to act on ([issue 482](https://github.com/snyk/agent-scan/issues/482)).
4. **SARIF needs a file in the repository.** GitHub reads result paths relative to the repository root and needs a stable `ruleId` and path to match alerts across runs ([SARIF support](https://docs.github.com/en/code-security/reference/code-scanning/sarif-files/sarif-support)). A finding from a live server has no file unless it points at the config entry that declares the server.
5. **`--fail-on` and the SARIF upload can fight.** If the scan step fails, the upload step after it does not run. zizmor exits 0 in SARIF mode for this reason.
6. **Neither Rust peer uses `cargo-dist`.** Ramparts and zizmor both build release binaries with a hand-written matrix.
7. **Real configs are not strict JSON.** Agent Scan parses configs with a JSON5 parser ([pyproject.toml](https://github.com/snyk/agent-scan/blob/main/pyproject.toml)).

## Decision

Lintmark is one Rust binary. Rules are Rust code compiled into it. Only the collector touches files, processes, the network or the MCP protocol.

| Component | Choice | Reason |
| :--- | :--- | :--- |
| Language and runtime | Rust on the stable toolchain, pinned in `rust-toolchain.toml`, with `unsafe` code forbidden | One binary with no runtime to install on a runner, which is the owner's constraint of running on users' machines at no cost. Ramparts shows Rust does this job. The brief also wants it for the owner's Rust portfolio. |
| Static collection | `serde` and `serde_json` for saved `tools/list` JSON; a parser for config files that accepts comments and trailing commas and keeps source positions | Problem 7, and guarantee 2: a config with a comment must be scanned, not skipped. Positions give each finding its place in the file (problem 4). The crate is chosen in the collector's issue against those two requirements. |
| Live collection | `rmcp` as a client, with its child-process and streamable HTTP transports, on a `tokio` runtime that is created only when a live scan is asked for | Ramparts uses the same crate and transports. `rmcp` implements the `2026-07-28` specification and stays compatible with earlier ones. Creating the runtime only in live mode keeps static mode free of any network code path (guarantee 1). |
| Rule engine | One Rust trait; each rule is a pure function from the model to findings and carries its id, default severity and documentation page | The brief's design, which the research supports: rules compiled in can never be missing at run time (guarantee 2, and Ramparts' issue 150). |
| Text analysis | `regex`, run over the raw text and over a normalized view built with `unicode-normalization` | Problem 2. The `regex` crate does not backtrack, so a hostile description cannot stall the scan. |
| Rule documentation | One markdown file per rule under `docs/rules/`, embedded in the binary and served by GitHub Pages from `docs/` with no site generator | The page a finding links to, the SARIF help text and the terminal explanation are the same file, so they cannot disagree (guarantees 4 and 5). No build tool to maintain. |
| Pin file | `lintmark.lock` as JSON with sorted keys: per server and tool, a SHA-256 hash (`sha2`) of each part of the definition in canonical form | Problem 3: R003 can name the part that changed without storing any description text. Sorted JSON gives the same file for the same input (guarantee 3) and uses the parser already present. |
| CLI | `clap` | Both Rust peers use it. |
| Reports | Terminal text, JSON through `serde`, and SARIF 2.1.0 through a small set of `serde` structs in this crate; findings sorted in a fixed order, no timestamps, evidence escaped | Guarantees 3 and 4. zizmor carries its own SARIF types rather than a general SARIF crate. Each SARIF result has a stable rule id, a repository path and a fingerprint (problem 4). |
| Exit codes | Set by `--fail-on` alone, the same in every output format, with a separate code for an incomplete scan | Guarantee 2. The Action handles the upload order, so the CLI needs no special case for SARIF. |
| GitHub Action | A composite action, `action.yml` at the root of this repository, that downloads the release binary, runs the scan, uploads the SARIF file, and only then fails the job if `--fail-on` was met | The brief's design and the way `zizmor-action` is built. Uploading before failing solves problem 5. |
| Tests | `cargo test`; fixtures are data files (configs and `tools/list` JSON); `insta` snapshots for the three report formats; one small fixture server, built from `rmcp`'s server side as a development dependency, serves any fixture for live-mode tests | Rules are testable without a running server, as the brief requires. Snapshots make any change to an output format a reviewed diff (guarantees 3 and 5). The fixture server keeps the repository on one toolchain. |
| Quality gates | `cargo fmt --check`, `cargo clippy -- --deny warnings`, `cargo test`, `cargo audit --deny warnings`, locked builds, CodeQL | What Ramparts, zizmor and `rmcp` run in CI. |
| Releases | `cargo-dist` for binaries on GitHub Releases for Linux, macOS and Windows; the crate published to crates.io | The brief's choice. It generates the release workflow one maintainer would otherwise write by hand. crates.io is the owner's requirement for `v1.0.0`. |

### What the decision rules out

- **No network code outside the live collector.** No telemetry, no update check, no remote rule or schema download.
- **No model, and no model SDK,** in the binary or the Action.
- **No rules loaded at run time.** No YARA, no rule files on disk, no plugins.
- **No second toolchain in the repository.** No Python or Node for the build, the fixtures, the documentation site or the Action.
- **No `unsafe` code** in this crate.
- **No use of `rmcp` or `tokio` outside the collector.** The rule engine and the reporters stay synchronous and free of the protocol library.
- **No sandbox of its own.** Lintmark does not try to isolate a server it starts.

## Alternatives Considered

The brief's proposal was adopted with changes; four other directions were weighed against it.

- **The brief's proposal as written.** Adopted for the language, the MCP client, the CLI, the rule design, the Action and the release tooling. The evidence that confirmed it is Ramparts, which runs the same language and client for the same job, and zizmor, which ships the same product shape the same way. Changed in five places, each from a problem above: a normalized text view (2), per-part hashes in the pin file (3), findings anchored to a repository file (4), upload before failing in the Action (5), and a config parser that accepts comments (7).
- **Python with the official Python MCP SDK,** as Agent Scan and Cisco do. This is the strongest alternative: the two most used scanners chose it, the Python SDK is the reference implementation, and rules are quicker to write. Not chosen because its advantages are weakest here and its cost is highest here. Half the reason the peers use Python is model libraries, and Lintmark calls no model. Every runner would need a Python runtime or `uv`, and Agent Scan ended up building standalone binaries on top of its package.
- **TypeScript on Node,** as the MCP Inspector is. Not chosen: no maintained scanner among the peers uses it (mcp-shield, the one found, has had no push since April 2025), and it also needs a runtime on the runner.
- **YARA rules, through `yara-x`,** as Cisco and Ramparts do. Not chosen: rule files outside the binary are how Ramparts shipped an install that found nothing, and Lintmark's rules are a fixed, documented set, not a signature feed. YARA would return if user-written rules move from the horizons into a phase.
- **A general SARIF crate, and a hand-written release matrix.** Both are reasonable and both are the fallback. `serde-sarif` is maintained, but Lintmark writes a dozen SARIF fields. A hand-written matrix is what both Rust peers use, and it replaces `cargo-dist` if `cargo-dist` gets in the way.

## Consequences

The decision buys a tool that installs as one file and can prove it touches nothing, at the price of slower development and a thinner margin over the nearest competitor than the brief assumed.

### Positive

- One binary, no runtime, no key: the Action downloads it and runs it, and an air-gapped reviewer can do the same.
- Guarantee 1 is structural. Only the collector can reach a process or the network, and only its live path does.
- Rules cannot go missing, and each rule's page, help text and fixtures live beside its code.
- Protocol changes land in one module.
- The stack is the one the owner wanted to show.

### Trade-offs

- **Rust is slower to write than Python, for one part-time maintainer.** Mitigation: a small dependency set, rules as pure functions with fixtures first, and a roadmap that orders work without dating it.
- **Fixed rules will miss subtle injection text and will flag some harmless text.** Cisco's issues show both. Mitigation: the cases from those issues become fixtures; suppressions need a written justification; the false-positive rate on public servers is measured and published; a local-model check stays on the horizon. Revisit if the published rate misses its target.
- **The margin over Ramparts is thin.** It could add a lockfile and an Action. Mitigation: Lintmark's distinction is a set of guarantees (no key, no network, stable ids), not a feature list, and the documents claim only that. Revisit the positioning if Ramparts gains an offline-only mode.
- **`rmcp` moves fast:** three major versions so far, weekly releases. Mitigation: it is imported only by the collector, and the fixture server tests the live path on every change.
- **The MCP specification moves too.** The `2026-07-28` revision changed how a client and server negotiate. Mitigation: the README states the supported revisions, and static mode depends only on the shape of a tool definition.
- **Two execution models share one binary:** a synchronous core and an asynchronous live collector. Mitigation: the boundary is the collector's interface, and the ruled-out list forbids `tokio` beyond it.
- **`cargo-dist` is a dependency neither Rust peer takes,** with 346 open issues. Mitigation: the hand-written matrix is the documented fallback.
- **Lintmark has no sandbox.** A live scan runs the server's command. Mitigation: static mode is the default, live mode must be asked for, and the documentation tells users to run live scans of untrusted servers in a container. No mitigation inside the tool; revisit if a portable sandbox becomes practical.
- **A live scan with no config file has nowhere to appear in GitHub code scanning.** Its findings show in the terminal and JSON only. No mitigation; it is documented.
- **Sources not opened.** The MCP specification site was not read, so the exact fields of a tool definition come from the SDK's and a peer's READMEs and must be checked against the specification when the collector is built. `cargo-dist`'s documentation was not read, so how much work it saves is an estimate. crates.io was not opened, so whether the name `lintmark` is still free is unchecked.

## Review Notes

Pending the challenge pass.
