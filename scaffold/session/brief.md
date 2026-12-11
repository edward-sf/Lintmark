# Brief

The owner's brief, word for word, then each question with its answer, then the playback.

## Sources

1. **The owner's first message** (2026-12-11), quoted in full below.
2. **The attached file** `Project brief MCP server security linter.md`, which that message attached, copied in full below.

`README.md` begins with `<!-- scaffold:template-readme -->`, so it is Scaffold's own and not part of the brief.

## The owner's first message

> I've attached a project brief for Lintmark. Let's begin our first session.

## The attached file

Copied byte for byte inside the fence, so its headings are not headings of this file.

````markdown
# Project brief: Lintmark, an MCP server security linter

Dec 10, 2026 · @Edward Simpson-Fitzgibbon

## Summary

Lintmark is a Rust CLI and GitHub Action that audits MCP servers for security and quality problems before they are connected to an agent. It inspects tool definitions statically and can also connect to a running server to check its behavior over time. The output is a scored report plus SARIF for GitHub code scanning.

**Problem.** Agents treat tool descriptions as trusted instructions. A malicious or careless MCP server can hide instructions in its descriptions, ask for broad access, or change its tools after a user approved them. Most teams install servers from registries with no review step at all.

## Goals and non-goals

**Goals**

- Catch the most common MCP risks with deterministic, explainable rules.
- Fit into CI: severity thresholds, exit codes, SARIF output.
- Work offline against a config or manifest, or live against stdio and HTTP servers.
- Every finding cites its rule, the evidence and a fix.

**Non-goals**

- A runtime proxy or firewall. Enforcement at request time belongs in the AI gateway.
- Judging whether a server's purpose is legitimate.
- LLM-based classification in v0.1. A local-model check can come later as an option.

## Users and use cases

| User | Use case |
| --- | --- |
| Security or platform engineer | Review a server before approving it for an organization's agents |
| MCP server author | Run the Action in CI so every release is checked before publishing |
| Team running approved servers | Pin each server's tool definitions and get alerted when they change |
| You, in your governance role | Evidence for an approved-server list, and a natural feed into the AI gateway's allowlist |

## MVP scope and rule set

v0.1 ships eight rules, three output formats and a pin file. Rule ids are stable so suppressions and docs never break.

| Rule | Checks for | Severity |
| --- | --- | --- |
| R001 Hidden instructions | Description text aimed at the model ("ignore previous", "do not tell the user"), invisible Unicode (zero-width, bidi, tag characters), HTML or markdown comments | High |
| R002 Cross-tool shadowing | A tool description that refers to or redefines another server's tools | High |
| R003 Definition drift | Names, descriptions or schemas that differ from the pinned versions | High |
| R004 Over-broad capability | Tools taking raw shell commands, arbitrary file paths or URLs with no constraints | Medium |
| R005 Weak input schema | Missing types, no required fields, unbounded strings for paths or commands, open `additionalProperties` | Medium |
| R006 Sensitive parameters | Parameters that ask for tokens, passwords or keys, or exfiltration-shaped fields like "conversation history" | Medium |
| R007 Transport hygiene | HTTP servers without TLS or auth; stdio servers launched from unpinned package versions | Medium |
| R008 Metadata quality | Missing descriptions, duplicate names, extreme description lengths | Low |

**Outputs:** terminal report, JSON, and SARIF 2.1.0; exit codes set by a `--fail-on` severity threshold; a pin file (lintmark.lock) recording a hash of each server's tool definitions.

## Architecture and tech stack

A collector turns any input (a config file, a manifest or a live server) into one normalized model. The rule engine only ever sees that model, so rules are testable without a running server.

&#91;embedded content: linter data flow · 7 components\]

Static and live inputs meet at the collector, so every rule works the same in both modes.

| Layer | Choice | Why |
| --- | --- | --- |
| Language | Rust | Single static binary, fast, fits your Rust portfolio |
| MCP client | Official Rust SDK (`rmcp`), stdio and streamable HTTP | Speaks the real protocol for live mode; confirm maturity in week 1 |
| Inputs | `.mcp.json`, Claude Desktop config, raw `tools/list` JSON, or a live server | Covers how people actually configure servers |
| Rules | One Rust trait; each rule has an id, severity, docs link and fixture tests | Easy to add rules and to explain findings |
| Text analysis | `regex`, Unicode property checks for invisible and bidi characters | Deterministic, no model needed |
| CLI | `clap`, `serde` | Standard |
| Releases | `cargo-dist` for cross-platform binaries; crates.io | Free and automated |
| GitHub Action | Composite action that downloads the release binary and uploads SARIF | Runs on the user's runner, so nothing for you to host |

## Zero-cost operations plan

The running cost is $0 because the linter is a binary that runs on its users' machines and runners. There is no service.

- **No hosting.** Binaries on GitHub Releases and crates.io; the Action runs on the caller's runner.
- **No model calls.** Every rule is deterministic.
- **Free docs.** One page per rule on GitHub Pages, linked from each finding.
- **Fixtures as the demo.** The deliberately flawed test servers live in the repo and double as the README walkthrough.
- **Small maintenance surface.** MCP spec revisions are the main upkeep. State the supported spec versions in the README and add rules only with fixtures.

## Milestones

Five weeks part-time to v0.1, with the fixture corpus built first so every rule is test-driven.

1. **Week 1:** Prior-art check; fixture corpus of 8 to 10 deliberately flawed MCP servers plus 2 clean ones; normalized model; static mode from config and manifest files.
2. **Week 2:** Rules R001, R004, R005 and R008; terminal and JSON output.
3. **Week 3:** Live collection over stdio and streamable HTTP, sandboxed; rules R002, R006 and R007.
4. **Week 4:** Pin file and drift rule R003; SARIF output; `--fail-on` exit codes.
5. **Week 5:** GitHub Action; rule docs site; v0.1.0 release. Scan a set of popular public servers, report issues privately to maintainers, then publish an aggregate write-up that names no unpatched server.

## Success criteria and portfolio signals

**v0.1 is done when:**

- Every flaw in the fixture corpus is caught, and the clean fixtures produce no high-severity findings.
- The false-positive rate on the public-server scan is measured and published, with a target set after week 3.
- SARIF findings appear in the GitHub Security tab of a demo repo.
- A static scan of a typical server finishes in under two seconds.

**What a hiring manager sees:**

- Production Rust with a clean CLI and cross-platform releases.
- Security judgment: a threat model, explainable rules, responsible disclosure.
- Standards fluency: MCP, SARIF, GitHub code scanning.
- A direct line to your governance work and the AI gateway.

## Risks and open questions

| Risk | Mitigation |
| --- | --- |
| Overlap with existing scanners (for example Invariant Labs' mcp-scan) and the official MCP Inspector | Week-1 prior-art check. The differentiator is CI-native SARIF, a pin file for drift, deterministic offline rules, and per-rule docs |
| False positives on R001 heuristics | Evidence snippets in every finding; per-rule suppressions that require a written justification |
| MCP spec churn | Supported spec versions stated in the README; the collector isolated behind the normalized model |
| Running untrusted servers in live mode | Static mode by default; live mode documented for containers with no secrets and no network beyond the server |

**Open questions**

- Whether to add an optional local-model check for subtler injection text after v0.1.
- How many public servers to include in the published scan.
- Name: "lintmark" looked free on crates.io on Dec 11, 2026. The only similar GitHub project, LintMark, is a Markdown formatter, so the README should lead with "MCP security linter". Reserve the crate early.
````
