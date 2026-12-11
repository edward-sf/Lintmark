# Domain-peer research

Stage 2 notes for Lintmark, written on 2026-12-11 from the playback confirmed in `scaffold/session/brief.md`. Every link was opened in this session, through the GitHub API or over HTTPS. Star counts, versions and dates are as read on that day.

The core requirement the peers were chosen for: tell a reviewer, with evidence, whether an MCP server's tool definitions are dangerous before the server is connected to an agent, in a form a CI pipeline can act on.

## Peers

### Snyk Agent Scan (formerly Invariant Labs' mcp-scan)

- A scanner for MCP servers and agent skills that discovers the agent configurations on a machine and reports risks such as prompt injection and tool shadowing. It is the scanner the brief names: `invariantlabs-ai/mcp-scan` now resolves to [snyk/agent-scan](https://github.com/snyk/agent-scan), and its state file still defaults to `~/.mcp-scan`. [README](https://github.com/snyk/agent-scan/blob/main/README.md), [CLI reference](https://github.com/snyk/agent-scan/blob/main/docs/cli-reference.md)
- Stack: Python 3.10 or later, the official Python MCP SDK pinned as `mcp[cli]==1.30.0`, `pydantic`, `aiohttp`, `regex`, `detect-secrets`. [pyproject.toml](https://github.com/snyk/agent-scan/blob/main/pyproject.toml)
- Deployment: run with `uvx snyk-agent-scan@latest`, or a standalone binary from GitHub Releases for Linux, macOS and Windows. No npm package. [README](https://github.com/snyk/agent-scan/blob/main/README.md)
- Decision, collection: it has no offline input. It starts each stdio server by running the command in the config and connects to each remote URL to read tool descriptions. It asks for consent per server, and `--dangerously-run-mcp-servers` skips the prompt. Its README tells users to scan untrusted configs in a sandbox. [README, Security Warning](https://github.com/snyk/agent-scan/blob/main/README.md#security-warning)
- Decision, analysis: findings come from local checks plus the hosted Agent Scan API, which needs a `SNYK_TOKEN` and has a daily limit on the free tier. Tool names and descriptions are sent to Snyk with secrets redacted. [README, Analysis and Validation](https://github.com/snyk/agent-scan/blob/main/README.md#analysis-and-validation)
- Decision, output: terminal and `--json`; `--ci` exits non-zero when findings or operational failures remain. The CLI reference lists no SARIF format. [CLI reference](https://github.com/snyk/agent-scan/blob/main/docs/cli-reference.md)
- Lesson, offline: a user asked for an offline or air-gapped full scan because tool descriptions may not leave their network. The maintainer answered "No and not on the roadmap." [Issue 378](https://github.com/snyk/agent-scan/issues/378)
- Lesson, pinning: `--storage-file` is now a no-op that "does not read or write local scan state", so the open-source tool no longer keeps a local pin. [CLI reference](https://github.com/snyk/agent-scan/blob/main/docs/cli-reference.md) A user reports that the earlier tool pinning hashed only the description, leaving the input schema outside the pin, and argues that alerting on every change is too noisy to act on. This is a user's report, not the maintainers' statement. [Issue 482](https://github.com/snyk/agent-scan/issues/482)
- Lesson, stability: the CLI reference warns that issue and risk names and JSON field names "may change between releases", and v0.6 replaced the v0.5 issue codes with a different risk-based output. Users are told to pin a v0.5.x release so a workflow does not silently switch formats. [CLI reference](https://github.com/snyk/agent-scan/blob/main/docs/cli-reference.md), [CHANGELOG](https://github.com/snyk/agent-scan/blob/main/CHANGELOG.md)
- Lesson, distribution: the Python package gained binary builds at 0.3.11, built with PyInstaller, and dropped npm at 0.2.1. [CHANGELOG](https://github.com/snyk/agent-scan/blob/main/CHANGELOG.md)
- Open false-positive reports include [issue 412](https://github.com/snyk/agent-scan/issues/412) and [issue 472](https://github.com/snyk/agent-scan/issues/472).
- 3,337 stars, Apache-2.0, v0.7.4 released 2026-12-10, closed to outside contributions. [Repository](https://github.com/snyk/agent-scan)

### Cisco MCP Scanner

- A Python tool that scans MCP servers and tools with three engines that run together or alone: YARA rules, an LLM analyzer, and the Cisco AI Defense API. [README](https://github.com/cisco-ai-defense/mcp-scanner/blob/main/README.md)
- Stack: Python 3.11.4 or later, the official Python MCP SDK `mcp[cli]>=2.0.0`, `yara-python`, `litellm`, `fastapi`, tree-sitter grammars for source analysis. [pyproject.toml](https://github.com/cisco-ai-defense/mcp-scanner/blob/main/pyproject.toml)
- Deployment: `uv tool install --python 3.13 cisco-ai-mcp-scanner`, as a CLI or a REST API server. [README](https://github.com/cisco-ai-defense/mcp-scanner/blob/main/README.md)
- Decision, offline mode: a `static` subcommand scans pre-generated `tools/list` JSON with no live server. Its documentation calls this deterministic, "CI/CD ready" and fit for air-gapped environments. The YARA engine needs no key; the LLM and Cisco API engines do. [Static scanning](https://github.com/cisco-ai-defense/mcp-scanner/blob/main/docs/static-scanning.md)
- Decision, scope: it scans tools, prompts, resources and server instructions, not tools alone. [README](https://github.com/cisco-ai-defense/mcp-scanner/blob/main/README.md)
- Decision, output: summary, detailed, table and raw JSON formats, with an "incomplete scan" shape in the JSON schema. The output formats page lists no SARIF. [Output formats](https://github.com/cisco-ai-defense/mcp-scanner/blob/main/docs/output-formats.md)
- Decision, spec churn: live scans negotiate MCP `2026-07-28` through `server/discover` and fall back to the legacy `initialize()` for older servers. [README](https://github.com/cisco-ai-defense/mcp-scanner/blob/main/README.md)
- Lesson, false positives from regex heuristics: the tool-poisoning rule fired HIGH on five tools whose descriptions use "CRITICAL", "MUST" and "ALWAYS" to document correct API usage. [Issue 235](https://github.com/cisco-ai-defense/mcp-scanner/issues/235) Two patterns with an unbounded `[^\n]*` flagged seven of 115 tools, all false, because MCP descriptions are usually one long line. [Issue 237](https://github.com/cisco-ai-defense/mcp-scanner/issues/237) A third matched restrictive language, the inverse of its target. [Issue 252](https://github.com/cisco-ai-defense/mcp-scanner/issues/252)
- 1,142 stars, Apache-2.0, 4.8.8 released 2026-11-30. [Repository](https://github.com/cisco-ai-defense/mcp-scanner)

### Ramparts (Highflame, formerly Javelin)

- A scanner for MCP servers and agent skill files that combines YARA rules, LLM analysis and drift detection. `getjavelin/ramparts` now resolves to [highflame-ai/ramparts](https://github.com/highflame-ai/ramparts). [README](https://github.com/highflame-ai/ramparts/blob/main/README.md)
- Stack: Rust, with `rmcp` 3.13 as the MCP client (the `client`, `transport-child-process` and `transport-streamable-http-client` features), `clap` 4.6, `serde`, `regex`, `unicode-normalization`, `yara-x`, `sha2`, `tokio` and `reqwest`. [Cargo.toml](https://github.com/highflame-ai/ramparts/blob/main/Cargo.toml)
- Deployment: `cargo install ramparts`, or release binaries; v0.9.1 carries 12 assets. The release workflow is a hand-written build matrix over six targets that uses `cargo-zigbuild` on Linux. It does not use cargo-dist. [README](https://github.com/highflame-ai/ramparts/blob/main/README.md), [release.yml](https://github.com/highflame-ai/ramparts/blob/main/.github/workflows/release.yml)
- Decision, evasion: every YARA rule also runs over a normalized view with invisible and zero-width characters stripped and NFKC folding applied, and over base64 and hex decoded views, so a keyword split by zero-width characters or spelled in fullwidth letters still matches. [README](https://github.com/highflame-ai/ramparts/blob/main/README.md)
- Decision, drift: it fingerprints server configs and individual tool definitions against a stored baseline and flags a change after approval. A committed lockfile that pins the SHA-256 of each tool's name, description and input schema is its maintainer's own open proposal. [README](https://github.com/highflame-ai/ramparts/blob/main/README.md), [Issue 97](https://github.com/highflame-ai/ramparts/issues/97)
- Decision, output and CI: terminal, JSON, SARIF 2.1.0 and a markdown report, with a gate that exits 1 on a HIGH finding and OWASP MCP Top 10 tags on every finding. SARIF was added on request. [README](https://github.com/highflame-ai/ramparts/blob/main/README.md), [Issue 96](https://github.com/highflame-ai/ramparts/issues/96) The repository root has no `action.yml`, so there is no GitHub Action of its own. [Repository](https://github.com/highflame-ai/ramparts)
- Decision, live safety: before starting an `npx` or `uvx` stdio server it checks the package against OSV.dev and does not start one with a malicious-package record, or when the check cannot complete. [README](https://github.com/highflame-ai/ramparts/blob/main/README.md)
- Lesson, rules shipped outside the binary: `cargo install` shipped without the YARA rules, so a default install reported no findings. [Issue 150](https://github.com/highflame-ai/ramparts/issues/150) Skill scans loaded no rules unless run from the rules folder "and still report a clean result". [Issue 166](https://github.com/highflame-ai/ramparts/issues/166)
- Lesson, auth: servers whose token comes from the IDE always fail the live scan. [Issue 139](https://github.com/highflame-ai/ramparts/issues/139)
- 100 stars, Apache-2.0, v0.9.1 released 2026-12-10. [Repository](https://github.com/highflame-ai/ramparts)

### Tencent A.I.G MCP Scan

- The MCP scanner inside Tencent's AI red-teaming platform: an "AI Agent-driven" audit of an MCP server's source directory or of a running server. [mcp-scan README](https://github.com/Tencent/AI-Infra-Guard/blob/main/mcp-scan/README.md)
- Stack: Python 3.10 or later for the scanner, published as `aig-mcp-scan`; the platform around it is a Go backend with a web front end, deployed with Docker Compose. [mcp-scan pyproject.toml](https://github.com/Tencent/AI-Infra-Guard/blob/main/mcp-scan/pyproject.toml), [README](https://github.com/Tencent/AI-Infra-Guard/blob/main/README.md)
- Decision, analysis: the scan is driven by an LLM and takes an API key. A regex pre-scan for high-risk patterns runs first and feeds the agent's context. [mcp-scan README](https://github.com/Tencent/AI-Infra-Guard/blob/main/mcp-scan/README.md)
- Decision, output: the CLI writes SARIF 2.1.0 by default. The rules array always declares MCP01 to MCP10 plus Name Confusion, Rug Pull and Tool Shadowing, even when nothing is found, and each result carries a rule id, a level, a file and line, and `partialFingerprints`. [mcp-scan README](https://github.com/Tencent/AI-Infra-Guard/blob/main/mcp-scan/README.md)
- 7,935 stars for the whole platform, Apache-2.0, v4.6.14 released 2026-12-10. [Repository](https://github.com/Tencent/AI-Infra-Guard)

### zizmor (neighbouring domain)

zizmor audits GitHub Actions workflows, not MCP servers. It is here because it is the production example of the product shape the playback fixes: deterministic, offline security rules with a documentation page each, delivered through CI with SARIF. It is not counted as evidence for the language choice.

- A static analysis tool for CI/CD definitions. [README](https://github.com/zizmorcore/zizmor/blob/main/README.md)
- Stack: Rust, `clap`, `serde`, `regex`, its own `zizmor-sarif` crate for SARIF, and `insta` for snapshot tests. [Cargo.toml](https://github.com/zizmorcore/zizmor/blob/main/Cargo.toml)
- Deployment: Homebrew, PyPI (`pip install zizmor`, `uvx zizmor`), `cargo install --locked zizmor`, and GitHub release binaries. [Installation](https://github.com/zizmorcore/zizmor/blob/main/docs/installation.md) Release binaries come from a hand-written matrix of five targets with `actions/attest`; PyPI wheels come from `maturin`. It does not use cargo-dist. [release-binaries.yml](https://github.com/zizmorcore/zizmor/blob/main/.github/workflows/release-binaries.yml), [release-pypi.yml](https://github.com/zizmorcore/zizmor/blob/main/.github/workflows/release-pypi.yml)
- Decision, the Action: `zizmor-action` is a composite action in its own repository. It takes a `version` input, installs a wheel that it checks against a SHA-256 recorded per version, runs the scan, and uploads the SARIF file with `github/codeql-action/upload-sarif`. [action.yml](https://github.com/zizmorcore/zizmor-action/blob/main/action.yml), [action.sh](https://github.com/zizmorcore/zizmor-action/blob/main/action.sh)
- Decision, noise control: three personas, with the default tuned for "high-signal, low-noise" findings; findings can be ignored with a comment or in a config file; each finding links to its audit's documentation. [Usage](https://github.com/zizmorcore/zizmor/blob/main/docs/usage.md)
- Decision, SARIF and exit codes: in SARIF mode it exits 0 even with findings, because SARIF consumers expect results inside the file and treat a non-zero exit as a tool failure. [Usage, Exit codes](https://github.com/zizmorcore/zizmor/blob/main/docs/usage.md)
- Decision, offline: it has an offline mode in which it does not access the Internet, and it selects that mode by default when no GitHub token is set. It also exits 3 when no inputs were collected, instead of reporting a clean run. [Usage, Operating Modes](https://github.com/zizmorcore/zizmor/blob/main/docs/usage.md)
- 7,296 stars, MIT, v1.33.1 released 2026-11-22. [Repository](https://github.com/zizmorcore/zizmor)

## Opened but not peers

- **MCP Inspector**, which the brief names as an overlap. It is "a developer tool for inspecting" MCP servers through a web UI, a CLI and a TUI, written in TypeScript and run with `npx`. Its README describes no security rules, so it does not solve the core requirement. [README](https://github.com/modelcontextprotocol/inspector/blob/main/README.md)
- **mcp-shield**, a TypeScript scanner with 555 stars. Its last push was 2025-04-26, so it is not maintained and was left out. [Repository](https://github.com/riseandignite/mcp-shield)
- **rmcp**, the official Rust MCP SDK the brief proposes. It implements the stable MCP `2026-07-28` specification "while remaining fully compatible with" `2025-11-25` and earlier. Version 3.13.0 was released 2026-12-09, a week after 3.12.1. It follows semantic versioning, and it is on its third major version. [README](https://github.com/modelcontextprotocol/rust-sdk/blob/main/README.md), [VERSIONING.md](https://github.com/modelcontextprotocol/rust-sdk/blob/main/VERSIONING.md), [Releases](https://github.com/modelcontextprotocol/rust-sdk/releases)
- **cargo-dist**, which the brief proposes for releases. It is maintained: v0.34.0 was released 2026-11-02 and the repository was pushed to on 2026-12-10. It has 346 open issues. [Repository](https://github.com/axodotdev/cargo-dist), [Releases](https://github.com/axodotdev/cargo-dist/releases)
- **GitHub's SARIF rules for code scanning.** The `ruleId` of a result "has to be the same across analysis" and file paths must be consistent, or each run opens a new alert and closes the old one. Paths are read relative to the repository root. GitHub uses `partialFingerprints` to match results and fills them in when missing. `properties.security-severity` makes a rule a security result and sets its critical, high, medium or low label. `help.markdown` is shown beside each result. [SARIF support for code scanning](https://docs.github.com/en/code-security/reference/code-scanning/sarif-files/sarif-support)

## Synthesis

### 1. Where the peers converge

- **Two ways in.** All four MCP scanners read agent config files and connect to live servers over stdio and HTTP. Cisco alone also takes saved `tools/list` JSON, and it is the mode it recommends for CI.
- **Running a server is treated as dangerous.** Agent Scan asks for consent per server and recommends a sandbox; Ramparts refuses to start a package with a malicious-package record.
- **Two detection layers.** Each has a deterministic pattern layer (YARA in Cisco and Ramparts, a regex pre-scan in Tencent, "local checks" in Agent Scan) and a semantic layer that needs a model or a vendor API. In every peer the full scan needs a key, and Snyk has ruled an offline full scan out.
- **CI by exit code and JSON.** All four emit machine-readable output and three document a failing exit code. SARIF 2.1.0 is in two of four (Ramparts, Tencent).
- **A shared taxonomy.** Ramparts and Tencent tag findings with the OWASP MCP Top 10; Cisco maps to its own taxonomy.
- **Binaries win in the end.** Agent Scan, a Python package, added standalone binaries. Both Rust projects ship release binaries for five or six targets from a hand-written build matrix.

### 2. Where the brief's stack diverges, and whether that is justified

The brief's differentiator is weaker than it says. Ramparts already ships SARIF 2.1.0, drift detection, deterministic rules, a CI gate and a Rust binary. What no peer has is the combination Lintmark fixes: a scan that needs no key and no network at all, a pin file committed to the repository, rule ids that stay stable with a page and fixtures for each, and a GitHub Action. That is a narrower gap, and the product documents should claim only that.

| Brief's proposal | Position | Evidence |
| --- | --- | --- |
| Rust | Keep | The two most used peers are Python, and the reason is the reference SDK and model libraries. Lintmark calls no model, so half of that reason is gone, and Agent Scan had to add binaries anyway. The fixed constraints (runs on the user's runner, no service, a static scan in under two seconds) fit a single binary. Ramparts shows Rust works for this exact job. |
| `rmcp` | Keep, behind the collector | Ramparts uses it as a client over stdio and streamable HTTP. It tracks the current specification and is released weekly. Three major versions in under two years means its API moves, so nothing outside the collector should import it. |
| `clap`, `serde`, `regex` | Keep | Both Rust projects use all three. |
| Unicode property checks | Extend | Ramparts scans a normalized view as well as the raw text. Checking for invisible characters alone misses fullwidth and other compatibility forms, which NFKC folds, and encoded payloads, which Ramparts decodes. NFKC does not fold look-alike letters from another script. `unicode-normalization` is what Ramparts uses. |
| Rules as a Rust trait, no YARA | Keep, a justified divergence | Cisco and Ramparts both use YARA. YARA rule files shipped outside the binary gave Ramparts a release that found nothing and said so as a clean result, and regex-in-YARA gave Cisco its false positives. Rules compiled into the binary with fixture tests avoid the first; the second is a property of the patterns, not of YARA. User-written rules are an extension. |
| `cargo-dist` | Keep, with a known fallback | Neither Rust project uses it; both hand-write a build matrix. It is maintained, and for one part-time maintainer it replaces that workflow. If it gets in the way, the fallback is the matrix both peers use. |
| Composite Action that downloads the binary and uploads SARIF | Keep, with changes | `zizmor-action` is composite and uploads SARIF. It also takes a `version` input and checks what it installs against a recorded hash, and it lives in its own repository; the brief's Action has neither a version nor a check. |
| SARIF 2.1.0 | Keep, with two constraints the brief does not mention | GitHub needs a file path inside the repository for each result, so a finding from a live server must point at the config entry that declares the server. And `--fail-on` must not turn a SARIF run into a failed upload: zizmor exits 0 in SARIF mode for that reason. |
| `lintmark.lock` hashing tool definitions | Keep, and widen | The pin must cover the whole definition (name, description, input schema, annotations), and the finding must say which part changed. A description-only hash is the failure reported against Agent Scan; the same report argues that alerting on every change is too noisy, which naming the changed part does not solve. |

### 3. Guarantees the peers treat as non-negotiable

1. **A server is never started or contacted unless the user asked for it.** Static analysis is the default; live mode is explicit.
2. **A scan that did not run is never reported as clean.** A missing rule set, an unreachable server or an unreadable file is a failure with its own exit code, not zero findings.
3. **Nothing leaves the machine.** No telemetry and no analysis API. This is the guarantee Agent Scan's users asked for and were refused.
4. **Secrets are redacted.** Environment values and headers from a config never appear in a report.
5. **Identifiers are stable.** A rule id means the same thing in every release, because suppressions, documentation links and GitHub's alert matching all depend on it.
6. **The same input gives the same output.**

### 4. Core and extension

- **Core, in every peer:** collecting definitions from config files and live servers; detecting instructions hidden in descriptions; cross-tool shadowing; a severity-ranked report; JSON; a failing exit code.
- **Extension, in some:** SARIF; drift detection; prompts, resources and server instructions; agent skill files; source-code analysis; known-vulnerability lookups for the launched package; model-based analysis; a REST server mode; machine-wide discovery of IDE configs; user-written rules; taxonomy tags.

For Lintmark, the confirmed `v1.0.0` already moves two of those extensions into the core: SARIF and drift detection. The rest stay out. Two are worth naming as the first horizons after `v1.0.0`, because every MCP peer has them and the brief does not: rules over prompts, resources and server instructions, and OWASP MCP Top 10 tags on findings. The lock file should carry a format version so that it can grow to cover them; a static input cannot supply them, so they are not pinned in `v1.0.0`.

## Quality gates (named, not installed)

For a Rust stack, from the CI of the two Rust projects:

- Formatting: `cargo fmt --check`. [Ramparts pr-check.yml](https://github.com/highflame-ai/ramparts/blob/main/.github/workflows/pr-check.yml), [zizmor ci.yml](https://github.com/zizmorcore/zizmor/blob/main/.github/workflows/ci.yml)
- Lint: `cargo clippy -- --deny warnings`. [zizmor ci.yml](https://github.com/zizmorcore/zizmor/blob/main/.github/workflows/ci.yml)
- Type check: `cargo check`, which Ramparts runs as "Check code without building". [Ramparts pr-check.yml](https://github.com/highflame-ai/ramparts/blob/main/.github/workflows/pr-check.yml)
- Tests: `cargo test`, with `insta` snapshot tests for report output as zizmor uses. [zizmor ci.yml](https://github.com/zizmorcore/zizmor/blob/main/.github/workflows/ci.yml), [zizmor Cargo.toml](https://github.com/zizmorcore/zizmor/blob/main/Cargo.toml)
- Dependency audit: `cargo audit --deny warnings`. [Ramparts pr-check.yml](https://github.com/highflame-ai/ramparts/blob/main/.github/workflows/pr-check.yml)
- Pinned toolchain: a `rust-toolchain.toml`, which Ramparts and `rmcp` both carry. [Ramparts](https://github.com/highflame-ai/ramparts/blob/main/rust-toolchain.toml), [rmcp](https://github.com/modelcontextprotocol/rust-sdk/blob/main/rust-toolchain.toml)
- Locked builds: a committed `Cargo.lock` and `--locked`, which zizmor calls "strongly recommended" for installs. [zizmor installation](https://github.com/zizmorcore/zizmor/blob/main/docs/installation.md)
- Static analysis: CodeQL, which `rmcp` runs. [rmcp workflows](https://github.com/modelcontextprotocol/rust-sdk/tree/main/.github/workflows)
- Generated output matches its source: snapshot tests over the JSON and SARIF reports, so a format change is a reviewed diff. [zizmor Cargo.toml](https://github.com/zizmorcore/zizmor/blob/main/Cargo.toml)

## Sources not opened, and what that leaves uncertain

No waiver was needed: web access worked and every claim above has a source that was opened.

- **modelcontextprotocol.io was not opened.** The specification's schema was read from its repository instead: a tool has `name`, `title`, `description`, `inputSchema`, `outputSchema`, `annotations`, `icons` and `_meta`, and a `tools/list` result is paginated with `nextCursor`. [schema.ts, 2026-07-28](https://github.com/modelcontextprotocol/modelcontextprotocol/blob/main/schema/2026-07-28/schema.ts)
- **docs.zizmor.sh was not opened.** zizmor's documentation was read from the `docs/` directory of its repository.
- **crates.io was not opened during the research.** After the Gate 1 presentation the owner ran `cargo search lintmark --limit 5` on 2026-12-11; it printed no crate, so the name was free that day. It is not held until a version is published.
- **cargo-dist's guides were not opened; its configuration reference was.** It lists static musl targets for x86-64 and ARM64 Linux, checksums, GitHub attestations, and an option to pin the actions in its generated workflow to commits. [Configuration reference](https://github.com/axodotdev/cargo-dist/blob/main/book/src/reference/config.md) How much work it saves is still an estimate.
- **`jsonc-parser`** was opened after the challenge pass named it: "a JSON parser and manipulator for Rust that supports comments and other JSON extensions", pushed to on 2026-12-09. [Repository](https://github.com/dprint/jsonc-parser) That it gives a position for every node and has a trailing-comma option was verified by the challenge agent, not by the author of these notes.
- **Cisco's and Ramparts' rule files were not read.** What their rules detect is taken from their READMEs and issues.

## Changes after the challenge pass

A fresh agent challenged the ADR drafted from these notes, and read sources of its own. Its findings corrected five things above, in place: what `zizmor-action` does; what NFKC folds; what Agent Scan's issue 482 says; who proposed Ramparts' lockfile; and whether prompts, resources and server instructions can be pinned from a static input. It also found the problem these notes missed: a config file holds no tool definitions, so a static scan of a config alone can evaluate only the transport rule. The ADR's review notes record what changed in the decision.

## Second round, after the owner's questions at Gate 1

At Gate 1 the owner asked how Lintmark can differ from Ramparts in a way that adds to what its users can do, said any addition must be secure, and said false positives must be designed for from research into approaches that work. These notes answer from sources opened on 2026-12-11.

### Ramparts, read again for what it does not do

- **Its approval record is a file on one machine.** Drift baselines are kept under `~/.ramparts/`. "First sight silently establishes the baseline", and re-baselining means deleting the file. So a fresh CI runner has no baseline, the first scan there approves whatever it sees, and no reviewer is shown an approval. [Security features, MCP Rug Pulls](https://github.com/highflame-ai/ramparts/blob/main/docs/security-features.md)
- **It reads a server's definitions only by connecting to it.** `scan` and `scan-config` both connect. `replay` re-renders a saved scan result in another format; it does not rescan. [Features](https://github.com/highflame-ai/ramparts/blob/main/docs/features.md), [CLI reference](https://github.com/highflame-ai/ramparts/blob/main/docs/cli.md)
- **Its known-vulnerability check needs the network** and fails soft: an outage is "treated as 'no findings'". [Features](https://github.com/highflame-ai/ramparts/blob/main/docs/features.md)
- **I found no way to suppress one finding.** The CLI reference and the configuration reference list a severity gate (`--fail-on-findings`) and a switch for the whole YARA layer, and nothing per finding. [CLI reference](https://github.com/highflame-ai/ramparts/blob/main/docs/cli.md), [Configuration](https://github.com/highflame-ai/ramparts/blob/main/docs/configuration.md)
- **It competes on coverage.** 52 YARA rules, a model layer, agent skill files and skill bundles, known-vulnerability lookups, cross-origin analysis, a REST server and an MCP server mode. [README](https://github.com/highflame-ai/ramparts/blob/main/README.md)
- **Its roadmap overlaps Lintmark's, and has not moved.** Its maintainer opened four proposals on 2026-04-26: a lockfile of hashes ([97](https://github.com/highflame-ai/ramparts/issues/97)), analysis of dangerous tool combinations across servers ([98](https://github.com/highflame-ai/ramparts/issues/98)), a YAML rule format ([99](https://github.com/highflame-ai/ramparts/issues/99)) and automatic fixes for config problems ([100](https://github.com/highflame-ai/ramparts/issues/100)). All four were still open on 2026-12-11; three have no comments. Proposal 98 asks, as an open question, "How to handle false positives". Proposal 100 names four config problems worth fixing: secrets written into `env` blocks, `http://` transports, over-broad allowed directories, and unpinned `npx` or `uvx` packages.
- **No peer document names a check over tool annotations.** A search of every peer document saved in this session for `readOnlyHint`, `destructiveHint` and `annotations` found them only in the MCP schema. Rule files were not read, so this is not proof that no such check exists.
- **No peer publishes how often it is right.** The READMEs of Agent Scan, Cisco MCP Scanner and Ramparts, and Ramparts' detector reference, give no false-positive rate or benchmark. Ramparts says "inaccuracies are inevitable". [README](https://github.com/highflame-ai/ramparts/blob/main/README.md)

### False positives in MCP scanners: what the fixes show

- **One Cisco rule needed three fixes in seven weeks.** The first bounded an unlimited gap between a verb and its object to 40 characters and added a guard for negations such as "secret-free". [PR 244](https://github.com/cisco-ai-defense/mcp-scanner/pull/244), merged 2026-10-20. The second stopped the gap crossing a full stop or semicolon, because "Returns only cached results; this tool never contacts the network" was flagged as coercion. [PR 276](https://github.com/cisco-ai-defense/mcp-scanner/pull/276), merged 2026-10-22. The third added guards for consent steps ("Only call this tool after the user has confirmed") and negated disclosure ("Never include the private key in your response"). [PR 316](https://github.com/cisco-ai-defense/mcp-scanner/pull/316), merged 2026-12-05.
- **Each fix shipped cases on both sides.** PR 276 added seven cases that must not fire, taken from real servers including Microsoft's Azure server, and five that must.
- **The lesson in those fixes:** forceful or restrictive wording is not evidence. A pattern has to match inside one clause, allow for negation, and be tested against near misses from real descriptions.
- **A finding that cites nothing in the input cannot be checked.** Agent Scan's model judge reported a secret because of its own redaction marker, with "no file/line to point to". One user found 22 of 27 high findings in a scan of 163 skills were this pattern. The report is open. [Issue 412](https://github.com/snyk/agent-scan/issues/412)

### How established analysers keep false positives down

- **Google's Tricorder** counts an "effective false positive": "any report from the tool where a user chooses not to take action". A new analyser must be easy to understand with a clear fix, and "developers should feel that we are pointing out an actual issue at least 90% of the time", measured by running it "on existing code" and manually checking a sample. Results are shown at code review, where a rate under 10% is enforced, and analysers with a high "not useful" rate are put on probation or turned off. It also found that usage drops when developers must open a dashboard or run a separate tool. [Sadowski et al., ICSE 2015](https://static.googleusercontent.com/media/research.google.com/en//pubs/archive/43322.pdf)
- **zizmor** gives every finding a severity and a confidence, and has three personas. The default is for "high-signal, low-noise, actionable security findings"; the auditor persona adds "findings that are likely to be false positives", for people who review by hand. Some audits produce only auditor-level results. [Usage, Using personas](https://github.com/zizmorcore/zizmor/blob/main/docs/usage.md)
- **CodeQL** gives every query a `@precision` of low, medium, high or very-high, "the proportion of query results that are true positives". [Query metadata style guide](https://github.com/github/codeql/blob/main/docs/query-metadata-style-guide.md) GitHub reads the same value from SARIF as `properties.precision`, orders results by it, and uses it with the severity to decide what is shown by default. [SARIF support](https://docs.github.com/en/code-security/reference/code-scanning/sarif-files/sarif-support)
- **Ruff** adds every new rule in preview, where it stays "for at least one minor release before being promoted to stable". [Versioning](https://github.com/astral-sh/ruff/blob/main/docs/versioning.md) Every pull request gets an ecosystem report: "a diff of linter and formatter behavior before and after the changes" on real projects. [CONTRIBUTING](https://github.com/astral-sh/ruff/blob/main/CONTRIBUTING.md)
- **Clippy** keeps lints that "have occasional false positives" (pedantic) and "new lints that are still under development" (nursery) off by default. [README](https://github.com/rust-lang/rust-clippy/blob/main/README.md) `cargo lintcheck` runs it on a fixed set of crates and saves the warnings, to "check the diff and spot new or disappearing warnings". [lintcheck](https://github.com/rust-lang/rust-clippy/blob/main/lintcheck/README.md)

### What the second round means for Lintmark

Six practices recur, and each has a cheap form here.

1. **A default set a team can gate on, and a second set for manual review.** zizmor's personas, Clippy's groups and Ruff's preview all keep unproven or noisy checks out of the default.
2. **A check earns the default set by measurement on real input,** not by its author's judgement: Tricorder's 90% bar.
3. **A corpus of real input, re-run on every change, with the diff shown:** Ruff's ecosystem report and Clippy's lintcheck. For Lintmark this is a snapshot test over saved definitions from public servers.
4. **Every check ships near misses that must not fire,** and each false-positive report becomes one: Cisco's fixes.
5. **Evidence that exists in the input,** and patterns that match within a clause: Agent Scan's issue 412 and Cisco's fixes.
6. **A stated precision in the SARIF file,** which GitHub already uses to order results.

On Ramparts: Lintmark cannot win on coverage and should not try, because each added detector adds false positives. What Ramparts does not have, and its design makes hard, is an approval that lives in the repository and is reviewed like code, a scan that says something useful without starting anything, and a stated rate for each check.

### Sources not opened in the second round

- **The Communications of the ACM article** "Lessons from Building Static Analysis Tools at Google" refused the request, so the Tricorder paper by the same team, hosted by Google, was read instead. Its text was extracted from the PDF by a script; the quotations are from that extraction.
- **Semgrep's rule-testing guide** was not found at the path tried and is not cited.
- **Peers' rule files are still unread,** so what their rules match is taken from their documents, issues and pull requests.
- **Ramparts' behaviour was read from its documents, not observed.** No peer was installed or run.
