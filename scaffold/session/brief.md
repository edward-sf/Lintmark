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

## Questions and answers

Asked one at a time on 2026-12-11. Each answer is the option the owner chose, in the words of that option.

### 1. What `v1.0.0` means

**Asked:** Your brief defines when v0.1 is done, but the roadmap I write runs to v1.0.0. What must be true for you to call Lintmark v1.0.0 (generally available)?

**Options offered:**

- Stable v0.1 scope: The brief's eight rules, three outputs, pin file and GitHub Action, with rule ids, CLI flags, lintmark.lock and the JSON format frozen under semver, and the published false-positive target met on the public-server scan.
- Plus outside adoption: The stable scope above, and Lintmark's Action is running in the CI of MCP servers or teams other than you.
- Plus local-model check: The stable scope above, and the optional local-model check for subtler injection text (your first open question) has shipped.

**The owner's answer:** "Stable v0.1 scope"

### 2. Which of the stack is fixed

**Asked:** The next stage tests your brief's stack against real projects in this domain (mcp-scan, for one, is Python). Which parts of the brief's tech-stack table are decided, and which may the research overturn?

**Options offered:**

- Rust fixed, rest open: Rust is the point of the project (the brief's portfolio signal is 'Production Rust'). rmcp, clap, serde, regex, cargo-dist and the composite Action are proposals that research may keep or replace.
- Whole table fixed: Every row is decided. Research only checks maturity and records the table as your decision.
- Everything open: Rust is a proposal too. Research may recommend another language if the peers point that way.

**The owner's answer:** "Everything open"

### 3. License

**Asked:** The brief publishes Lintmark on crates.io and GitHub Releases but names no license. Which license should the LICENSE file carry?

**Options offered:**

- MIT: Shortest and most permissive. No explicit patent grant.
- Apache-2.0: Permissive, with an explicit patent grant and a NOTICE requirement.
- MIT OR Apache-2.0: Dual license, the convention for Rust crates. Users pick either; the repo carries both texts.
- Proprietary: No LICENSE file; the source stays all rights reserved even though the repo is public.

**The owner's answer:** "MIT OR Apache-2.0"

### 4. The owner's correction to the first playback

After reading the first playback, the owner wrote:

> I'd also like this available on crates.io as part of `v1.0.0` if we go with Rust as the language.

The playback below carries that change in "What `v1.0.0` means", "Distribution and license" and assumption 3.

## Playback

Presented to the owner on 2026-12-11 and revised the same day after the correction above. It is confirmed only if a `## Confirmation` heading follows it.

### Product statement

Lintmark is a security linter for MCP servers: a CLI and a GitHub Action that audit a server's tool definitions before the server is connected to an agent. It inspects the definitions statically from a config file or manifest, can connect to a running server over stdio or HTTP, and pins each server's definitions so that a later change is reported. Its output is a scored report in the terminal, JSON, and SARIF 2.1.0 for GitHub code scanning.

It is for security and platform engineers who approve servers for an organisation's agents, MCP server authors who want every release checked in CI, teams that run approved servers and want an alert when their tools change, and the owner in their governance role, as evidence for an approved-server list that feeds the AI gateway's allowlist.

It should exist because agents treat tool descriptions as trusted instructions, so a malicious or careless server can hide instructions in its descriptions, ask for broad access, or change its tools after a user approved them, and most teams install servers from registries with no review step.

What the brief says makes it distinct from the scanners those people can use today (it names Invariant Labs' mcp-scan and the official MCP Inspector): SARIF output made for CI, a pin file for drift, deterministic rules that run offline, and a documentation page for every rule. The research stage tests that claim.

The name is Lintmark, as the owner gave it.

### What `v1.0.0` means

The scope the brief gives v0.1, made stable:

- the eight rules R001 to R008, the terminal, JSON and SARIF 2.1.0 outputs, `--fail-on` exit codes, the `lintmark.lock` pin file and the GitHub Action all ship;
- rule ids, CLI flags, the `lintmark.lock` format and the JSON format are frozen under semantic versioning;
- the false-positive rate on the public-server scan is published and meets the target the brief says is set after week 3;
- the brief's v0.1 criteria still hold: every flaw in the fixture corpus is caught, the clean fixtures produce no high-severity finding, SARIF findings appear in the GitHub Security tab of a demo repository, and a static scan of a typical server finishes in under two seconds;
- if the stack decision is Rust, Lintmark is available on crates.io, as the owner requires.

Outside adoption and the local-model check are not required for `v1.0.0`.

### Constraints

**Fixed**, each from the brief:

- It costs nothing to run: no hosted service and no model calls. It runs on its users' machines and CI runners. ("The running cost is $0 because the linter is a binary that runs on its users' machines and runners. There is no service.")
- Rules are deterministic and explainable, and every finding cites its rule, the evidence and a fix.
- It works offline against a config or manifest, and live against stdio and HTTP servers, with static mode the default.
- It fits CI: a severity threshold sets the exit code, and SARIF 2.1.0 goes to GitHub code scanning.
- Rule ids are stable, so suppressions and documentation links never break.

**Open**, by the owner's answer "Everything open": every row of the brief's tech-stack table is a proposal that research may keep or replace. That is Rust; the official Rust MCP SDK `rmcp`; `clap` and `serde`; `regex` with Unicode property checks; `cargo-dist` and crates.io; and a composite GitHub Action that downloads a release binary. No stack is chosen yet.

### Distribution and license

Open source under `MIT OR Apache-2.0`, the owner's choice. Distributed as release binaries on GitHub Releases, through a package registry, and as a GitHub Action, with one documentation page per rule on GitHub Pages. The registry is crates.io if the stack decision is Rust, which the owner requires for `v1.0.0`; with any other language the registry is open with the rest of the stack.

### Non-goals

- A runtime proxy or firewall: enforcement at request time belongs in the AI gateway.
- Judging whether a server's purpose is legitimate.
- LLM-based classification in v0.1. A local-model check may come later as an option, and `v1.0.0` does not need it.

### Assumptions

Each is the agent's, made in place of a question, for the owner to correct.

1. The owner is the only reviewer, so pull requests need zero approvals.
2. "Single static binary" is a reason the brief gives for Rust, not a requirement of its own. Research weighs it; it does not rule out a stack that needs a runtime.
3. Because Rust is open, the "Production Rust" portfolio signal waits for the stack decision. Publishing on crates.io is required for `v1.0.0` only if that decision is Rust. Reserving the crate name also waits for that decision at Gate 1, unless the owner reserves it from their own crates.io account sooner.
4. "Five weeks part-time" is a plan, not a deadline. The roadmap orders the work and does not date it.
5. GitHub is the only CI platform with first-class support (the Action and code scanning). Other CI systems use the CLI, its exit codes and its JSON or SARIF files.
6. The brief's two remaining open questions, whether to add a local-model check after v0.1 and how many public servers the published scan covers, stay open and are not part of what `v1.0.0` means.

## Confirmation

The owner, on 2026-12-11, after reading the revised playback:

> Yes, confirmed
