# ADR-0001: A single Rust binary with compiled-in rules

- **Status:** Accepted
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
- Rule documentation is on GitHub Pages.
- If the language is Rust, Lintmark is on crates.io by `v1.0.0`.

**Open:** when asked which parts of the stack table were decided, the owner answered "Everything open". Every row above, Rust included, was a proposal for the research to test.

### Peers reviewed

Four production MCP scanners, and one linter from a neighbouring domain that has the product shape the constraints fix. Sources were opened on 2026-12-11.

| Peer | Link | Stack | What it tells us |
| :--- | :--- | :--- | :--- |
| Snyk Agent Scan (formerly mcp-scan) | [snyk/agent-scan](https://github.com/snyk/agent-scan) | Python, official Python MCP SDK, hosted analysis API | The reference scanner needs a vendor token and sends descriptions off the machine; an offline scan is "not on the roadmap" ([issue 378](https://github.com/snyk/agent-scan/issues/378)). It must start each server to read any description. It dropped its local pin state and warns that its finding names and JSON may change between releases. It added standalone binaries to a Python package. |
| Cisco MCP Scanner | [cisco-ai-defense/mcp-scanner](https://github.com/cisco-ai-defense/mcp-scanner) | Python, official Python MCP SDK, YARA, LiteLLM | It has an offline mode over saved `tools/list` JSON and recommends it for CI. Its regex heuristics flag forceful but harmless descriptions ([issue 235](https://github.com/cisco-ai-defense/mcp-scanner/issues/235), [issue 237](https://github.com/cisco-ai-defense/mcp-scanner/issues/237)). |
| Ramparts | [highflame-ai/ramparts](https://github.com/highflame-ai/ramparts) | Rust, `rmcp`, `clap`, `serde`, `regex`, `unicode-normalization`, `yara-x` | Rust and `rmcp` already do this job in production, with SARIF, drift detection and a CI gate. Rule files shipped outside the binary once produced an install that found nothing and reported clean ([issue 150](https://github.com/highflame-ai/ramparts/issues/150)). Its maintainer has proposed a committed lockfile of hashes, still open ([issue 97](https://github.com/highflame-ai/ramparts/issues/97)), and it has no Action. |
| Tencent A.I.G MCP Scan | [Tencent/AI-Infra-Guard](https://github.com/Tencent/AI-Infra-Guard/blob/main/mcp-scan/README.md) | Python scanner driven by an LLM; Go platform | SARIF 2.1.0 is its default output, with every rule declared even when nothing is found and `partialFingerprints` on each result. Every scan takes a model key. |
| zizmor (GitHub Actions linter) | [zizmorcore/zizmor](https://github.com/zizmorcore/zizmor) | Rust, `clap`, `serde`, `regex`, its own SARIF crate, `insta` | How a deterministic, offline security linter is shipped: a page per audit, ignores by comment or config, an exit code of its own when nothing was collected, exit 0 in SARIF mode, and release binaries from a hand-written matrix. Its Action is a composite action in its own repository that takes a `version` input, installs a build it checks against a recorded SHA-256, and uploads SARIF ([action.sh](https://github.com/zizmorcore/zizmor-action/blob/main/action.sh)). |

The official MCP Inspector, which the brief names as an overlap, was opened and set aside: it is a tool for inspecting servers and has no security rules ([README](https://github.com/modelcontextprotocol/inspector/blob/main/README.md)).

### Problems found in the brief's proposal

The research, the challenge pass and the owner's review at Gate 1 confirmed the language and most of the libraries. They found twelve problems. None overturns the proposal; several change the product.

1. **The differentiator is narrower than the brief says.** The brief lists SARIF, a pin file for drift and deterministic offline rules as what sets Lintmark apart. Ramparts has SARIF 2.1.0, drift detection against a stored baseline and a CI gate, in Rust, and its maintainer has proposed a lockfile for it. What no peer has is the combination: no key and no network at all, a pin file committed to the repository, stable rule ids with a page each, and an Action. Ramparts keeps its own record of what was approved in a file under the user's home folder, written silently the first time it sees a server ([security features](https://github.com/highflame-ai/ramparts/blob/main/docs/security-features.md)). On a fresh CI runner nothing has been approved, and no reviewer is ever shown an approval.
2. **A config file holds no tool definitions.** `.mcp.json` and the Claude Desktop config say how a server is launched. Agent Scan has to start each server "to retrieve tool descriptions" ([README](https://github.com/snyk/agent-scan/blob/main/README.md#security-warning)). So an offline scan of a config alone can evaluate one rule of eight, and reporting that as clean is the failure Ramparts' issue 150 describes.
3. **A hash cannot be reviewed.** The brief's pin file records "a hash of each server's tool definitions". A re-pin is then a diff of hex strings, and a drift finding cannot show what changed. A user reports that Agent Scan's pinning hashed only the description, leaving the schema outside the pin, and that alerting on every change is too noisy to act on ([issue 482](https://github.com/snyk/agent-scan/issues/482)).
4. **A tool is more than a name, a description and a schema.** The current specification gives a tool `name`, `title`, `description`, `inputSchema`, `outputSchema`, `annotations`, `icons` and `_meta` ([schema](https://github.com/modelcontextprotocol/modelcontextprotocol/blob/main/schema/2026-07-28/schema.ts)). A pin that covers three of them lets a server change the title an approval screen shows.
5. **Checking for invisible characters is not enough.** Ramparts runs every rule again over a normalized view because a keyword can be split by zero-width characters or spelled in fullwidth letters.
6. **Secrets sit where the brief's rules read.** R007 reads the launch command and the address. Real configs put tokens in arguments and in query strings, so quoting either as evidence would put a token in a SARIF file.
7. **SARIF needs a file in the repository.** GitHub reads result paths relative to the repository root and needs a stable `ruleId` and path to match alerts across runs ([SARIF support](https://docs.github.com/en/code-security/reference/code-scanning/sarif-files/sarif-support)). A finding from a live server has no file unless it points at the config entry that declares the server.
8. **`--fail-on` and the SARIF upload can fight.** If the scan step fails, the upload step after it does not run. zizmor exits 0 in SARIF mode for this reason.
9. **Real configs are not strict JSON.** Agent Scan parses configs with a JSON5 parser ([pyproject.toml](https://github.com/snyk/agent-scan/blob/main/pyproject.toml)).
10. **"Sandboxed" live collection is not something this tool can deliver.** The brief's third week says live collection is "sandboxed", while its risk table says live mode is "documented for containers". No peer sandboxes a server itself; Agent Scan tells users to run it in a container.
11. **Neither Rust peer uses `cargo-dist`.** Ramparts and zizmor both build release binaries with a hand-written matrix.
12. **Evidence and suppressions do not keep false positives down.** The brief's answer to false positives is an evidence snippet in every finding and suppressions with a justification. Cisco's scanner needed three fixes to one rule in seven weeks, each after users reported harmless descriptions flagged High ([PR 244](https://github.com/cisco-ai-defense/mcp-scanner/pull/244), [PR 276](https://github.com/cisco-ai-defense/mcp-scanner/pull/276), [PR 316](https://github.com/cisco-ai-defense/mcp-scanner/pull/316)). Analysers that keep their users decide what runs by default from measurement. Google's Tricorder admits a check only if it is right at least 90% of the time on existing code ([Sadowski et al.](https://static.googleusercontent.com/media/research.google.com/en//pubs/archive/43322.pdf)). zizmor, Clippy and Ruff each keep noisy or unproven checks out of the default set ([zizmor usage](https://github.com/zizmorcore/zizmor/blob/main/docs/usage.md), [Clippy README](https://github.com/rust-lang/rust-clippy/blob/main/README.md), [Ruff versioning](https://github.com/astral-sh/ruff/blob/main/docs/versioning.md)).

## Decision

Lintmark is one Rust binary. Rules are Rust code compiled into it. Only the collector touches files, processes, the network or the MCP protocol, and its live half can be left out of a build.

| Component | Choice | Reason |
| :--- | :--- | :--- |
| Language and runtime | Rust on the stable toolchain, pinned in `rust-toolchain.toml` | One binary with no runtime to install on a runner, which is the owner's constraint of running on users' machines at no cost. Ramparts shows Rust does this job. The brief also wants it for the owner's Rust portfolio. |
| Package layout | One package at the repository root, with an `include` list that covers the source and `docs/rules/` | The rule pages are embedded from `docs/rules/`, and a package in a subdirectory cannot publish files outside itself. crates.io is the owner's requirement. |
| What each input feeds | A config feeds R007. A config with `lintmark.lock` feeds every rule but R003, from the pinned definitions. A saved `tools/list` feeds the definition rules. A live scan feeds all eight. Each rule on each server gets a status: evaluated, or not evaluated and why | Problem 2 and guarantee 2. Using the pin file as the offline source of definitions needs no second snapshot format. |
| Static collection | `jsonc-parser` for every input file. It accepts comments and trailing commas and gives a position for every node. Duplicate keys are reported, not resolved. A `tools/list` file with a `nextCursor` is cut short and makes the scan incomplete | Problem 9, and guarantee 2: a config with a comment must be scanned, not skipped, and a hostile config must not hide a server behind a duplicate key. Positions give each finding its line (problem 7). |
| Live collection | `rmcp` as a client, with its child-process and streamable HTTP transports, on a `tokio` runtime. All of it sits behind a Cargo feature that is on by default. Redirects are off, `rmcp`'s OAuth feature is off, lists are read to the last page, and a timeout and a size limit each end in an incomplete scan | Ramparts uses the same crate and transports. `rmcp` implements the `2026-07-28` specification and stays compatible with earlier ones. A build without the feature contains no network or process code at all, which makes guarantee 1 testable. |
| TLS | `rustls`, reading the operating system's trust store | No system TLS library to link, so the binary stays self-contained; Ramparts also uses `rustls`. The system store lets a team scan an internal server behind a corporate certificate. |
| Redaction | Done in the collector: the model keeps the command, the package and its version, the names of environment variables and headers, and an address as scheme, host, port and path. For R007 it also keeps three facts, worked out before the values are dropped: whether a value is written in the file or taken from the environment, whether a written value has the shape of a credential, and whether the command is a shell or a download piped into one | Problem 6 and guarantee 6. What the model never holds, no rule or reporter can print. The three facts let R007 report a committed credential by its position and name alone. |
| Rule engine | One Rust trait; each rule is a pure function from the model to findings and carries its id, default severity and documentation page. A rule holds one or more named checks, and each check is marked as in the default set or the audit set | The brief's design, which the research supports: rules compiled in can never be missing at run time (guarantee 2, and Ramparts' issue 150). Checks let one rule hold a precise part and a noisy part without splitting a rule id (problem 12). |
| Text analysis | `regex`, run over the raw text and over a view with invisible characters removed and compatibility forms folded by `unicode-normalization` (NFKC). A pattern matches inside one clause, with a bounded gap and a guard for negation. Forceful words alone are not a match | Problem 5. The `regex` crate does not backtrack, so a hostile description cannot stall the scan. Each of Cisco's three fixes narrowed a pattern in one of these ways (problem 12). |
| Precision | A corpus directory of saved `tools/list` responses from public servers, each with its source and licence, and a file of labels that marks every finding on the corpus right or wrong. A snapshot test records the findings on the corpus, so a pull request that changes a rule shows what it adds and removes. A second test fails when a finding has no label, when a default check is wrong one time in ten or more, or when a rule page states a rate other than the computed one | Problem 12. This is Ruff's ecosystem report and Clippy's lintcheck in a form the repository already has, `insta` snapshots ([Ruff CONTRIBUTING](https://github.com/astral-sh/ruff/blob/main/CONTRIBUTING.md), [lintcheck](https://github.com/rust-lang/rust-clippy/blob/main/lintcheck/README.md)). The 10% bar is Tricorder's. |
| Pin file | `lintmark.lock`: a format version and, per server and tool, the whole tool object in canonical JSON with its SHA-256 hash (`sha2`). Canonical form is written by Lintmark's own small writer (keys sorted, no optional whitespace, values as received) and fixed by a known-hash fixture | Problems 3 and 4. The whole object means a new field in a later specification is pinned without a format change. Stored text makes the re-pin diff reviewable and lets R003 show the field that changed. |
| Suppressions | A file in the user's repository, read by the same parser: rule id, server, tool, the hash of the definition, and a justification | A manifest or a live server has no source line to hold a comment. Tying a suppression to the hash makes it lapse when the definition changes. |
| Rule documentation | One markdown file per rule under `docs/rules/`, embedded in the binary. GitHub Pages serves `docs/` with its built-in Jekyll, configured to publish only the rule pages and an index, at `https://edward-sf.github.io/Lintmark/rules/<id>` | Pages is the owner's constraint. The terminal explanation and the SARIF help text are the same file as the page (guarantees 4 and 5). No site generator lives in the repository. A test rejects template delimiters in rule pages, so examples of injection text cannot break the build. |
| CLI | `clap` | Both Rust peers use it. |
| Reports | Terminal text, JSON through `serde`, and SARIF 2.1.0 through a small set of `serde` structs in this crate. Findings are sorted in a fixed order, there are no timestamps, and paths are relative to the working directory with forward slashes. Quoted text is escaped per destination, including GitHub Actions log commands. An incomplete scan is marked in SARIF as an unsuccessful run. Every finding names its check and its set, and each SARIF rule carries `properties.precision` from its measured rate | Guarantees 2, 3 and 4. GitHub orders results by `precision` ([SARIF support](https://docs.github.com/en/code-security/reference/code-scanning/sarif-files/sarif-support)). zizmor carries its own SARIF types rather than a general SARIF crate. Each result has a stable rule id, a repository path and a fingerprint (problem 7). |
| Exit codes | Set by `--fail-on` over the findings reported, the same in every output format, so the audit set counts only when it was asked for. An incomplete scan has its own code, which outranks the findings code | Guarantee 2. The Action handles the upload order, so the CLI needs no special case for SARIF. |
| GitHub Action | A composite action, `action.yml` at the root of this repository. It takes a `version` input whose default each release sets, checks the downloaded binary against the release's checksum, and takes a `binary` input so a pull request can test its own build. It uploads the SARIF file and then fails the job if `--fail-on` was met. On an incomplete scan it fails without uploading. A switch turns the upload off for repositories without code scanning. The README gives a workflow that also runs it on a schedule | The brief's design. Uploading before failing solves problem 8. Not uploading a partial result keeps GitHub from closing alerts for servers that were never scanned. A scheduled run compares a remote server with the committed pin file when no commit has happened, which a baseline kept on one machine cannot do on a fresh runner. |
| Tests | `cargo test`; fixtures are data files; `insta` snapshots for the three report formats and for the list of rule ids; one small fixture server built from `rmcp`'s server side as a test-only target. Five tests exist for the guarantees: a build without the live feature whose dependency tree has no `rmcp`, `tokio` or HTTP client; a static scan on Linux traced for network and process system calls; a marker secret placed in every config position and asserted absent from every output; a fixture server that shuffles its tools; and report bytes compared across the three operating systems. Every check has fixtures that must fire and near misses that must not, and a confirmed false-positive report becomes a near miss in the pull request that fixes it | Each guarantee in the product specification gets a test, not a convention. Cisco's fixes each shipped cases on both sides. The fixture server keeps the repository on one toolchain. |
| Quality gates | `cargo fmt --check`, `cargo clippy -- --deny warnings`, `cargo test`, `cargo audit --deny warnings`, `cargo package`, locked builds, CodeQL. `unsafe` code is forbidden in this crate as a house rule | What Ramparts, zizmor and `rmcp` run in CI. `cargo package` catches a rule page missing from the published crate. |
| Releases | `cargo-dist` for binaries on GitHub Releases: macOS, Windows, and statically linked Linux (musl) for x86-64 and ARM64, with checksums and GitHub attestations. The crate is published to crates.io in the same release | The brief's choice. Its configuration reference covers static musl targets, checksums, attestations and pinning its generated workflow's actions to commits ([reference](https://github.com/axodotdev/cargo-dist/blob/main/book/src/reference/config.md)). A static Linux binary runs on any distribution's container image. |

### What the decision rules out

- **No network or process code outside the live collector,** and none at all in a build without it. No telemetry, no update check, no remote rule or schema download.
- **No model, and no model SDK,** in the binary or the Action.
- **No rules loaded at run time.** No YARA, no rule files on disk, no plugins.
- **No second toolchain in the repository.** No Python or Node for the build, the fixtures, the documentation or the Action.
- **No use of `rmcp` or `tokio` outside the collector.** The rule engine and the reporters stay synchronous and free of the protocol library.
- **No secret value in the model.** Redaction is not a reporter's job.
- **No sandbox of its own.** Lintmark does not try to isolate a server it starts.
- **No write to `lintmark.lock` during a scan.**
- **No check in the default set without a measured rate.**
- **No feature that breaks a guarantee.** A lookup that needs the network, such as Ramparts' known-vulnerability check, is out.

## Alternatives Considered

The brief's proposal was adopted with changes; ten other directions were weighed against it.

- **The brief's proposal as written.** Adopted for the language, the MCP client, the CLI, the rule design, the Action and the release tooling. The evidence that confirmed it is Ramparts, which runs the same language and client for the same job, and zizmor, which ships the same product shape. Changed in eight places, each from a problem above:
  - a report of which rules ran, and the pin file as the offline source of definitions (2);
  - the pin file stores whole definitions with hashes, not hashes alone (3, 4);
  - text rules also read a normalized view (5);
  - secrets are dropped in the collector, and R007's auth check runs only in a live scan (6);
  - findings are anchored to a repository file (7);
  - the Action uploads before it fails (8);
  - the config parser accepts comments (9);
  - live scans are not sandboxed by Lintmark (10).
- **A pin file of hashes only,** as the brief words it. Not chosen: the old definition exists nowhere else, so a hash cannot show a reviewer what changed, and a config with a hash-only pin file could not be scanned offline. Its advantage is a small file with no server text in the repository. The owner approved storing definitions at Gate 1.
- **Python with the official Python MCP SDK,** as Agent Scan and Cisco do. This is the strongest alternative: the two most used scanners chose it, the Python SDK is the reference implementation, and rules are quicker to write. Not chosen because its advantages are weakest here and its cost is highest here. Half the reason the peers use Python is model libraries, and Lintmark calls no model. Every runner would need a Python runtime or `uv`, and Agent Scan ended up building standalone binaries on top of its package.
- **TypeScript on Node,** as the MCP Inspector is. Not chosen: no maintained scanner among the peers uses it (mcp-shield, the one found, has had no push since April 2025), and it also needs a runtime on the runner.
- **YARA rules, through `yara-x`,** as Cisco and Ramparts do. Not chosen: rule files outside the binary are how Ramparts shipped an install that found nothing, and Lintmark's rules are a fixed, documented set, not a signature feed. YARA would return if user-written rules move from the horizons into a phase.
- **The Action in its own repository,** as zizmor does. Not chosen for now: it is a second repository and a second release to keep in step, for one maintainer. It stays the fallback if testing the Action against unreleased builds proves awkward.
- **Competing with Ramparts on coverage:** skill files, prompts and resources, known-vulnerability lookups, a model layer. Not chosen: Ramparts ships all four with a vendor behind it, each added detector adds false positives, and the lookups need the network, which breaks guarantee 1. Lintmark differs in how a team uses it: an approval committed and reviewed in the repository, a scan that starts nothing, and a published rate for each check.
- **Analysis of dangerous tool combinations across servers,** which Agent Scan reports as "toxic flows" ([issue codes](https://github.com/snyk/agent-scan/blob/main/docs/issue-codes.md)) and Ramparts' maintainer has proposed ([issue 98](https://github.com/highflame-ai/ramparts/issues/98)). Not chosen for `v1.0.0`: it needs a classification of what each tool can do, and that proposal's own open question is how to handle the false positives. It is a horizon.
- **A confidence level on every finding, filtered by a flag,** which zizmor offers beside its personas. Not chosen for now: two sets are one switch to document and test, and a measured rate on the rule page says more than a three-word scale. It can be added later as a new field.
- **Hiding every existing finding when a team first adopts Lintmark,** so that only new findings fail a build. Not chosen: it would accept a poisoned tool that is already installed. A suppression needs a reason for each finding.
- **A general SARIF crate, a hand-written release matrix, and rule links to the tagged file on github.com.** All three are reasonable fallbacks. `serde-sarif` is maintained, but Lintmark writes a dozen SARIF fields. A hand-written matrix is what both Rust peers use. Linking to the file at its release tag would give each binary the page for its own version, but the owner asked for GitHub Pages.

## Consequences

The decision buys a tool that installs as one file and can show by test that it touches nothing, at the price of slower development and a thinner margin over the nearest competitor than the brief assumed.

### Positive

- One binary, no runtime, no key. The Action downloads it and runs it, and on a network with no way out it runs the same once the file is copied in.
- Guarantee 1 is tested, not asserted: a build without the live feature has no code that could open a socket, and a traced static scan shows it makes no such call.
- Rules cannot go missing, and each rule's page, help text and fixtures live beside its code.
- One file, `lintmark.lock`, is the approval record, the offline input and the drift baseline.
- A team can fail a build on the default set, because every check in it has a published rate.
- Protocol changes land in one module.
- The stack is the one the owner wanted to show.

### Trade-offs

- **Rust is slower to write than Python, for one part-time maintainer.** Mitigation: a small dependency set, rules as pure functions with fixtures first, and a roadmap that orders work without dating it.
- **Fixed rules will miss subtle injection text and will flag some harmless text.** Cisco's issues show both. The normalized view folds compatibility forms, not look-alike letters from another script, and Lintmark does not decode base64 or hex as Ramparts does. Mitigation: the default set holds only checks measured against the corpus; the cases from those issues become near-miss fixtures; suppressions need a written justification; the rate is published for each check; encoded text, look-alike letters and a local-model check are horizons. Revisit if a default check misses its target.
- **Lintmark does not compete with Ramparts on coverage, and the gap that remains could close.** Ramparts has more detectors. Its maintainer proposed a lockfile in April 2026 ([issue 97](https://github.com/highflame-ai/ramparts/issues/97)); it was still open, with no comments, on 2026-12-11. Mitigation: Lintmark's distinction is how it is used (an approval committed and reviewed, a scan that starts nothing, a published rate for each check, stable ids), and the documents claim only that. Outside adoption is not required for `v1.0.0`, so a similar tool costs the project little, and it gives a baseline to measure against. Revisit the positioning if Ramparts ships a committed lockfile or an offline mode, or if adoption becomes a goal.
- **The default set favours being right over catching everything.** An attack worded mildly lands in the audit set or is missed. Mitigation: the audit set exists for a manual review of an untrusted server, every finding says which set it came from, and the documentation says that a clean default scan is not proof of a safe server.
- **The corpus is labelled by a person, and a small corpus gives a rough rate.** A server with an unpatched problem is held out of the public corpus, so the rate is measured without it. Mitigation: each rule page states the size of the corpus beside the rate, and the snapshot test turns labelling into small steps.
- **The repository holds hostile text on purpose.** Fixtures and corpus entries contain injection text, and coding agents read this repository. Mitigation: that text lives in data files under one directory, reports escape it, and the agent instructions say to treat it as data.
- **A config alone gets one rule, R007, with four checks.** To check definitions offline, a user first pins them with a live scan, or saves a `tools/list` response. Mitigation: every report says which rules ran. The stricter alternative, exiting incomplete whenever a rule was not evaluated, was put to the owner at Gate 1 and not taken.
- **The pin file holds server text.** It is larger than a file of hashes, and descriptions, including hostile ones, are committed to the user's repository. Mitigation: the text is escaped, and it is the text the user is approving.
- **Every drift is a High finding,** whether a typo fix or a new instruction. Lintmark shows the change; it does not judge it. No mitigation in `v1.0.0`; grading drift by what it adds is a candidate horizon.
- **The repository's name becomes part of the product.** Released binaries carry the documentation address, and users' workflows carry the Action's name. GitHub redirects neither after a rename. Mitigation: none; the owner and repository name are fixed from the first release. The owner confirmed the name at Gate 1.
- **Each binary shows the rule page it shipped with, while the site shows the latest.** Mitigation: guarantee 5 means a rule's meaning does not change, so the two differ in wording, not in substance.
- **`rmcp` moves fast:** three major versions so far, weekly releases. Mitigation: it is imported only by the collector, and the fixture server tests the live path on every change.
- **The MCP specification moves too.** The `2026-07-28` revision changed how a client and server negotiate. Mitigation: the README states the supported revisions, the pin stores whole tool objects, and static mode depends only on the shape of a tool definition.
- **Two execution models share one binary:** a synchronous core and an asynchronous live collector. Mitigation: the boundary is the collector's interface, and the feature gate enforces it.
- **`cargo-dist` is a dependency neither Rust peer takes,** with 346 open issues, and the Action depends on the asset names it produces. Mitigation: its generated workflow is reviewed like any other; the hand-written matrix is the fallback, with the same asset names.
- **`cargo audit` as a required check can block an unrelated pull request** when a dependency gets an advisory. Mitigation: none beyond fixing or documenting the advisory; both the cost and the protection are the point.
- **Lintmark has no sandbox.** A live scan runs the server's command. Mitigation: static mode is the default, live mode must be asked for, and the documentation tells users to run live scans of untrusted servers in a container. Revisit if a portable sandbox becomes practical.
- **A live scan given only a command line has no file,** so its findings appear in the terminal and JSON and not in GitHub code scanning. Mitigation: server authors commit the config that launches their server.
- **Crate name.** The owner ran `cargo search lintmark --limit 5` on 2026-12-11 and it printed no crate, so the name `lintmark` was free that day. crates.io holds a name only once a version is published, so it can still be taken before the first release.
- **Not checked.** How GitHub Pages' Jekyll treats template delimiters inside code blocks, and how GitHub closes alerts missing from a new upload, are recalled, not read in this session; both are tested when the documentation site and the Action are built.

## Review Notes

A fresh agent ran the challenge pass against this record, the product specification and the research notes. It read sources of its own, including the MCP schema, `rmcp`'s transports and `zizmor-action`'s script. The decision to build one Rust binary with compiled-in rules held. Sixteen things around it changed.

**What the pass changed in the product specification:**

- Guarantee 1 gained "follows no redirect" and a definition of which servers a live scan may contact.
- Guarantee 2 was rewritten around rule status, after the pass pointed out that a config file holds no tool definitions, so the default mode on the main input could run one rule of eight. It now also covers truncated lists, timeouts and precedence over the findings code.
- Guarantee 3 was narrowed to what can be delivered: same bytes, working directory and binary, and order-independence for live scans.
- Guarantee 4 now covers CI log commands.
- Guarantee 5 now freezes exit codes and the suppression format.
- Guarantee 6 now covers arguments and query strings, where real configs keep secrets.
- The input table, the rule status entity, and R007's auth check moving to live scans are new.
- Prompts, resources and server instructions left the `v1.0.0` pin file, because a static input cannot supply them.

**What the pass changed in this record:**

- The pin file stores whole canonical definitions with a format version, where the draft stored four hashes per tool. The draft's reading of Agent Scan's issue 482 was wrong and is corrected in problem 3.
- The live collector moved behind a Cargo feature, with a build and a system-call trace that test guarantee 1. The draft called the guarantee "structural" on convention alone.
- New rows: package layout, input mapping, TLS, redaction, suppressions. The config parser is now named, where the draft deferred it.
- The Action gained a version input, checksum verification, a way to test unreleased builds, and the rule that an incomplete scan is not uploaded. What the draft attributed to `zizmor-action` was corrected after reading its script.
- "GitHub Pages with no site generator" became "GitHub Pages' built-in Jekyll, publishing only the rule pages".
- The claim that NFKC catches look-alike letters was narrowed to compatibility forms.
- Not sandboxing live scans is now listed as a change from the brief.
- `cargo-dist`'s configuration reference was read, and the release row now names static Linux targets, checksums and attestations.

**What held:** no dual write (the pin file is written only by an explicit command); no added infrastructure beyond `cargo-dist`; no vendor tie in the CLI, JSON or SARIF; Rust over Python; compiled-in rules; and the two-second target.

**The owner's review at Gate 1, on 2026-12-11.** The owner asked how Lintmark can differ from Ramparts in a way that adds to what its users can do, on the condition that "Any expansion must be secure", and whether a similar product matters for a portfolio project. On false positives the owner wrote: "We'll need to design with this in mind and research successful approaches." On the repository name: "That works. I think Lintmark is a strong, memorable name that signals what it does at a glance." A second round of research followed and is recorded in the research notes. It changed six things:

- Checks are in two sets, and a check enters the default set by measurement (problem 12, the rule engine row and the precision row).
- A labelled corpus of real definitions is a snapshot test, and each rule page publishes a rate for each check.
- Patterns match inside one clause, and every check has near-miss fixtures.
- R007 gains two checks on the launch settings, so that a scan that starts nothing has more to say.
- The Action's documentation covers a scheduled run, for remote servers that change without a commit.
- A feature that breaks a guarantee is ruled out, and competing with Ramparts on coverage is recorded as an alternative not chosen.

**Decided at Gate 1.** The owner approved the direction as written on 2026-12-11, with the words "Approve Gate 1". That settles the choices this record had left open: the pin file stores whole definitions; a scan in which some rule was not evaluated reports it and exits by its findings; checks are in two sets with a working target of under 10%, which the owner confirms once the rules exist; and R007 gains its two launch checks.
