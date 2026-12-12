# `Lintmark` — Roadmap to `v1.0.0`

All work toward General Availability is tracked under the single [**`v1.0.0` GitHub Milestone**](https://github.com/edward-sf/Lintmark/milestone/1), organized into **8 vertical phases** (`v0.1.0` → `v1.0.0`) using GitHub Parent Issues (`epic`) and native Sub-Issues.

Each phase ships runnable, tested, documented software rather than disconnected horizontal layers.

```mermaid
flowchart LR
    M1["v0.1.0 (#1)\nFirst findings"] --> M2["v0.2.0 (#10)\nThe rule set and the CI contract"]
    M2 --> M3["v0.3.0 (#17)\nConfig scans"]
    M3 --> M4["v0.4.0 (#22)\nLive scans"]
    M4 --> M5["v0.5.0 (#27)\nPin file and drift"]
    M5 --> M6["v0.6.0 (#33)\nGitHub code scanning"]
    M6 --> M7["v0.7.0 (#38)\nMeasured precision and the public scan"]
    M7 --> M8["v1.0.0 (#43)\nStable release"]
```

---

## Phase 1 — `v0.1.0`: First findings ([#1](https://github.com/edward-sf/Lintmark/issues/1))

**Goal:** A reviewer runs a released binary on a saved `tools/list` file and sees hidden instructions reported with their evidence and a fix.

### Sub-Issues
- [#2](https://github.com/edward-sf/Lintmark/issues/2) — Scaffold the Rust package, dev environment and CI
- [#3](https://github.com/edward-sf/Lintmark/issues/3) — Build the fixture corpus of flawed and clean definitions
- [#4](https://github.com/edward-sf/Lintmark/issues/4) — Read saved tools/list files into the normalized model
- [#5](https://github.com/edward-sf/Lintmark/issues/5) — Add the rule engine with two sets of checks and rule status
- [#6](https://github.com/edward-sf/Lintmark/issues/6) — Detect hidden instructions (R001)
- [#7](https://github.com/edward-sf/Lintmark/issues/7) — Measure checks against a corpus of real definitions
- [#8](https://github.com/edward-sf/Lintmark/issues/8) — Report findings in the terminal with safe escaping
- [#9](https://github.com/edward-sf/Lintmark/issues/9) — Release binaries and the crate

### Exit Criteria
- Running the released `v0.1.0` binary on a flawed fixture prints an R001 finding with its check, the quoted evidence and a fix.
- Running it on a file that is cut short or is not valid JSON says the scan is incomplete and does not print a clean result.
- The report lists, for each server, which rules were evaluated and which were not, with the reason.
- A description that contains terminal escape sequences is printed as visible codes.
- `cargo install lintmark --locked` installs the same version from crates.io.
- Every R001 check in the default set is wrong on fewer than one in ten of its findings on the corpus of real definitions.

---

## Phase 2 — `v0.2.0`: The rule set and the CI contract ([#10](https://github.com/edward-sf/Lintmark/issues/10))

**Goal:** A server author fails a CI job on a serious finding in their saved definitions and reads the same result as JSON.

### Sub-Issues
- [#11](https://github.com/edward-sf/Lintmark/issues/11) — Detect over-broad capability and weak input schemas (R004, R005)
- [#12](https://github.com/edward-sf/Lintmark/issues/12) — Detect sensitive parameters (R006)
- [#13](https://github.com/edward-sf/Lintmark/issues/13) — Check metadata quality (R008)
- [#14](https://github.com/edward-sf/Lintmark/issues/14) — Detect cross-tool shadowing (R002)
- [#15](https://github.com/edward-sf/Lintmark/issues/15) — Write JSON reports that are identical for identical input
- [#16](https://github.com/edward-sf/Lintmark/issues/16) — Set exit codes from --fail-on and from incomplete scans

### Exit Criteria
- Every flaw in the fixture corpus for R001, R002, R004, R005, R006 and R008 is caught by one of the two sets, and the clean fixtures produce no high-severity finding.
- `--fail-on high` exits with the findings code on a flawed fixture and with zero on a clean one.
- An unreadable input exits with the incomplete code even when findings were found.
- Two runs on the same input produce byte-identical JSON, and the same bytes on Linux, macOS and Windows.
- Every check in the default set is wrong on fewer than one in ten of its findings on the corpus.

---

## Phase 3 — `v0.3.0`: Config scans ([#17](https://github.com/edward-sf/Lintmark/issues/17))

**Goal:** A team scans the `.mcp.json` in their repository, with nothing started, and sees which servers are launched unsafely, with no secret in any output.

### Sub-Issues
- [#18](https://github.com/edward-sf/Lintmark/issues/18) — Read config files into the normalized model
- [#19](https://github.com/edward-sf/Lintmark/issues/19) — Drop secret values in the collector
- [#20](https://github.com/edward-sf/Lintmark/issues/20) — Check launch and transport hygiene from a config (R007)
- [#21](https://github.com/edward-sf/Lintmark/issues/21) — Prove that a static scan starts nothing

### Exit Criteria
- A scan of a config alone reports R007 findings on the line that declares each server, and lists the other rules as not evaluated.
- A marker secret placed in every position of a config appears in no output.
- A static scan traced on Linux makes no network or process system call.
- A config with comments and trailing commas is scanned, and one with a duplicate server key is reported.

---

## Phase 4 — `v0.4.0`: Live scans ([#22](https://github.com/edward-sf/Lintmark/issues/22))

**Goal:** A reviewer scans a running server over stdio or HTTP, only on request, and gets every rule but drift evaluated.

### Sub-Issues
- [#23](https://github.com/edward-sf/Lintmark/issues/23) — Add a fixture server for live tests
- [#24](https://github.com/edward-sf/Lintmark/issues/24) — Collect definitions from a live stdio server
- [#25](https://github.com/edward-sf/Lintmark/issues/25) — Collect definitions from a live HTTP server
- [#26](https://github.com/edward-sf/Lintmark/issues/26) — Check for missing authentication in a live scan (R007)

### Exit Criteria
- A live scan of the fixture server, over stdio and over streamable HTTP, reports the same findings as a static scan of the same definitions.
- The fixture server sending its tools in a different order produces a byte-identical report.
- A server that does not answer in time, or that redirects to another host, makes the scan incomplete.
- A build without the live feature has no `rmcp`, `tokio` or HTTP client in its dependency tree.
- A live scan contacts only the servers selected for it.

---

## Phase 5 — `v0.5.0`: Pin file and drift ([#27](https://github.com/edward-sf/Lintmark/issues/27))

**Goal:** A team commits `lintmark.lock`, reviews a re-pin as a diff, and is told which field of which tool changed.

### Sub-Issues
- [#28](https://github.com/edward-sf/Lintmark/issues/28) — Write tool definitions in canonical form and hash them
- [#29](https://github.com/edward-sf/Lintmark/issues/29) — Write lintmark.lock with an explicit command
- [#30](https://github.com/edward-sf/Lintmark/issues/30) — Scan pinned definitions offline
- [#31](https://github.com/edward-sf/Lintmark/issues/31) — Detect definition drift (R003)
- [#32](https://github.com/edward-sf/Lintmark/issues/32) — Suppress a finding with a justification

### Exit Criteria
- `lintmark pin` writes a `lintmark.lock` whose diff, after a server changes, shows the changed text.
- A scan of a changed server reports R003, naming the tool, the field, and its old and new value.
- A scan of a config with `lintmark.lock` evaluates every rule but R003 with no server started.
- No scan writes `lintmark.lock`.
- A suppression stops its finding until the definition changes, and then lapses.

---

## Phase 6 — `v0.6.0`: GitHub code scanning ([#33](https://github.com/edward-sf/Lintmark/issues/33))

**Goal:** A repository adds one workflow step and sees Lintmark's findings in its Security tab, on pull requests and on a schedule.

### Sub-Issues
- [#34](https://github.com/edward-sf/Lintmark/issues/34) — Write SARIF 2.1.0 reports for GitHub code scanning
- [#35](https://github.com/edward-sf/Lintmark/issues/35) — Publish a documentation page for every rule
- [#36](https://github.com/edward-sf/Lintmark/issues/36) — Add the GitHub Action
- [#37](https://github.com/edward-sf/Lintmark/issues/37) — Show findings in a demo repository

### Exit Criteria
- A demo repository that runs the Action shows Lintmark's findings in its Security tab, each linked to its rule page.
- A pull request that adds a flawed server shows the finding on the changed config line.
- A job that meets `--fail-on` fails after its SARIF file is uploaded, and an incomplete scan fails without uploading.
- Every rule has a page at its published address, and the binary prints the same text.
- The scheduled workflow in the demo repository has run and scanned its servers against the pin file.

---

## Phase 7 — `v0.7.0`: Measured precision and the public scan ([#38](https://github.com/edward-sf/Lintmark/issues/38))

**Goal:** A reader of any rule page sees how often each check is right on real servers, and reads what a scan of popular servers found.

### Sub-Issues
- [#39](https://github.com/edward-sf/Lintmark/issues/39) — Grow the corpus with Lintmark's own live scan
- [#40](https://github.com/edward-sf/Lintmark/issues/40) — Publish each check's measured rate
- [#41](https://github.com/edward-sf/Lintmark/issues/41) — Report problems found in public servers to their maintainers
- [#42](https://github.com/edward-sf/Lintmark/issues/42) — Publish the scan write-up

### Exit Criteria
- The corpus holds definitions from at least 25 public servers.
- Every rule page states each check's rate and the size of the corpus behind it, and a test fails when a stated rate differs from the computed one.
- Every check in the default set is under the target the owner has confirmed.
- Every problem found in a public server has been reported privately to its maintainer.
- The write-up is published and names no server with an unpatched problem.

---

## Phase 8 — `v1.0.0`: Stable release ([#43](https://github.com/edward-sf/Lintmark/issues/43))

**Goal:** A team can depend on Lintmark: its rule ids, flags, exit codes and file formats change only in a major version.

### Sub-Issues
- [#44](https://github.com/edward-sf/Lintmark/issues/44) — Freeze the public surface
- [#45](https://github.com/edward-sf/Lintmark/issues/45) — Write the installation, usage and upgrade guide
- [#46](https://github.com/edward-sf/Lintmark/issues/46) — Review the six guarantees and the brief's four tests
- [#47](https://github.com/edward-sf/Lintmark/issues/47) — Publish v1.0.0

### Exit Criteria
- Snapshot tests cover the rule ids, the CLI flags, the exit codes and the lock, suppression and JSON formats.
- A person who has not used Lintmark installs it and scans a config by following the published guide, without help.
- A static scan of a typical server finishes in under two seconds on a CI runner.
- A test for each of the six guarantees passes on `main`.
- `v1.0.0` is published on GitHub Releases and on crates.io.

### `v1.0.0` GA Release Checklist
- [ ] A test for each of the six guarantees passes on `main`.
- [ ] Every flaw in the fixture corpus is caught by one of the two sets, and the clean fixtures produce no high-severity finding.
- [ ] Every check in the default set is under the confirmed false-positive target, and each rule page states its rate and the corpus size.
- [ ] SARIF findings appear in the demo repository's Security tab.
- [ ] A static scan of a typical server finishes in under two seconds.
- [ ] Snapshot tests cover the rule ids, the CLI flags, the exit codes and the lock, suppression and JSON formats.
- [ ] Release binaries for macOS, Windows and Linux carry checksums and attestations, and the crate is on crates.io.
- [ ] Every rule's documentation page resolves at its published address.
- [ ] The README states the supported MCP specification revisions.
- [ ] `cargo audit` reports no advisory.
- [ ] No open issue reports a broken guarantee.
- [ ] The published scan write-up names no server with an unpatched problem.

---

## Post-`v1.0.0` Horizons (Future)
- Rules over prompts, resources and server instructions, which every MCP scanner studied covers.
- OWASP MCP Top 10 tags on findings.
- Text hidden by encoding (base64, hex) or by look-alike letters from another script.
- An optional check with a local model for injection text too subtle for fixed rules.
- More config formats, such as those of other editors and agents.
- Checks over a tool's annotations, such as a tool marked read-only whose definition says it writes or deletes.
- Dangerous combinations of tools across servers.
- Grading drift by what a change adds, so that a typo fix and a new instruction are not both High.
- A confidence level on every finding.
- Rules written by users.
- First-class support for CI systems other than GitHub.
