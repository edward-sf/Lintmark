# Lintmark: Product Specification

Lintmark is a security linter that tells the people who approve, publish or run MCP servers whether a server's tool definitions are safe to put in front of an agent, using fixed rules that run on their own machine or CI runner with no key and no network.

It is a command-line tool and a GitHub Action. It reads a server's definitions from a config file, a saved manifest or a running server, checks them against eight rules, compares them with a pin file, and reports findings in the terminal, as JSON and as SARIF 2.1.0 for GitHub code scanning.

## Problem

Agents treat a tool's description as trusted instructions, and nothing checks that text before it reaches the model.

From the owner's brief:

- A server hides instructions in a tool description ("do not tell the user", invisible Unicode, an HTML comment). The person approving the tool sees a normal description; the model reads the rest.
- A tool takes a raw shell command, any file path or any URL, so one approved tool is access to everything.
- A server changes a tool's description or schema after a user approved it, and nobody is told.
- A team installs a server from a registry and connects it the same day, with no review step at all.

From the research into existing scanners, for the owner to confirm at Gate 1:

- A security team cannot use the best-known scanner because it sends tool names and descriptions to a vendor's API, and an offline scan is "not on the roadmap". Source: Snyk Agent Scan, [issue 378](https://github.com/snyk/agent-scan/issues/378).
- A scanner flags five tools as HIGH tool poisoning because their descriptions say "CRITICAL" and "MUST" about correct API usage, so the reviewer learns to ignore the rule. Source: Cisco MCP Scanner, [issue 235](https://github.com/cisco-ai-defense/mcp-scanner/issues/235) and [issue 237](https://github.com/cisco-ai-defense/mcp-scanner/issues/237).
- A CI job that ignores a finding by its code breaks when the scanner's next release renames its findings and changes its JSON. Source: Snyk Agent Scan, [CLI reference](https://github.com/snyk/agent-scan/blob/main/docs/cli-reference.md).
- A scanner whose rule files were missing from the install reports a clean result. Source: Ramparts, [issue 150](https://github.com/highflame-ai/ramparts/issues/150) and [issue 166](https://github.com/highflame-ai/ramparts/issues/166).

## Target Users

Four kinds of user, each with a different reason to run the same scan.

- **Security and platform engineers** review a server before approving it for an organization's agents. They need a verdict they can defend: each finding with its rule, the text that triggered it and a fix. They also need the scan to run where the server's descriptions may not leave the network.
- **MCP server authors** want every release checked before it is published. They need one step in CI that fails the build on a serious finding and shows the rest in the GitHub Security tab.
- **Teams running approved servers** need to know when a server they approved is no longer the server they approved. They need a pin file in their repository and a finding that says which tool changed and which part of it.
- **The owner, in a governance role,** needs evidence for an approved-server list: a report per server that can feed an AI gateway's allowlist.

## Product Model and Scope

Lintmark is one open-source tool with no hosted edition, no account and no paid tier. It costs nothing to run because it is a binary on its users' machines and runners.

### What `v1.0.0` includes

- **Inputs:** `.mcp.json`, a Claude Desktop config, a saved `tools/list` response, or a live server over stdio or streamable HTTP. Static inputs are the default; a live scan happens only when asked for.
- **Eight rules** with stable ids:

  | Rule | Checks for | Severity |
  | :--- | :--- | :--- |
  | R001 Hidden instructions | Description text aimed at the model, invisible Unicode (zero-width, bidi, tag characters), HTML or markdown comments | High |
  | R002 Cross-tool shadowing | A tool description that refers to or redefines another server's tools | High |
  | R003 Definition drift | Names, descriptions or schemas that differ from the pinned versions | High |
  | R004 Over-broad capability | Tools taking raw shell commands, arbitrary file paths or URLs with no constraints | Medium |
  | R005 Weak input schema | Missing types, no required fields, unbounded strings for paths or commands, open `additionalProperties` | Medium |
  | R006 Sensitive parameters | Parameters that ask for tokens, passwords or keys, or exfiltration-shaped fields like "conversation history" | Medium |
  | R007 Transport hygiene | HTTP servers without TLS or auth; stdio servers launched from unpinned package versions | Medium |
  | R008 Metadata quality | Missing descriptions, duplicate names, extreme description lengths | Low |

- **Three outputs:** a terminal report, JSON, and SARIF 2.1.0. The report scores each server by the number of findings at each severity and the highest severity found.
- **A CI contract:** `--fail-on <severity>` sets the exit code, and an incomplete scan has an exit code of its own.
- **A pin file,** `lintmark.lock`, committed to the user's repository. It records a hash of each part of each tool's definition, so R003 can say what changed.
- **Suppressions** per rule, each with a written justification.
- **A GitHub Action** that runs the scan and uploads the SARIF file.
- **A documentation page for every rule,** linked from each finding.
- **Release binaries** for Linux, macOS and Windows, and the crate on crates.io.
- **Stability:** rule ids, CLI flags, the `lintmark.lock` format and the JSON format are frozen under semantic versioning.
- **A published scan** of popular public servers with its measured false-positive rate, which meets the target set once the rules exist. Issues are reported privately to maintainers first, and the write-up names no unpatched server.

`v0.1.0` is the first release with all of the above working; `v1.0.0` is the release where it is declared stable. Both must hold the brief's four tests: every flaw in the fixture corpus is caught, the clean fixtures produce no high-severity finding, SARIF findings appear in the GitHub Security tab of a demo repository, and a static scan of a typical server finishes in under two seconds.

### What comes later

- Rules over prompts, resources and server instructions. Every MCP scanner studied covers them; Lintmark records them from the start so the pin file covers them, and adds rules after `v1.0.0`.
- OWASP MCP Top 10 tags on findings, which two of the scanners studied already carry.
- An optional check with a local model for injection text too subtle for fixed rules.
- More config formats, such as those of other editors and agents.
- Rules written by users.
- First-class support for CI systems other than GitHub.

## Guarantees

Six statements Lintmark never breaks. Each is checked on every pull request.

1. **Lintmark is inert unless asked.** A static scan starts no process and opens no network connection. A live scan starts or contacts only the servers the user named for it. In no mode does Lintmark send telemetry, call a model or call an analysis service.
2. **A scan that did not finish is never reported as clean.** If an input cannot be read or parsed, a rule cannot run, or a server cannot be reached, Lintmark says so in every output format and exits with a code that is neither success nor the findings code.
3. **The same input gives the same output.** For the same inputs and the same Lintmark version, the JSON and SARIF reports are identical byte for byte.
4. **Every finding explains itself, safely.** A finding names its rule id, quotes the evidence that triggered it and gives a fix. Evidence quoted from a server is escaped, so control, bidi and invisible characters are shown as visible codes and never reach a terminal or viewer raw.
5. **A rule id means one thing forever.** A released id is never reused for a different check, and its documentation link keeps working. After `v1.0.0`, the CLI flags, the `lintmark.lock` format and the JSON format change only in a major version.
6. **Secrets stay out.** Values of environment variables, headers and URL credentials read from a config never appear in a report or in `lintmark.lock`.

## Architecture and Data Model

Lintmark is one binary with a one-way pipeline: a collector turns any input into one normalized model, and everything after the collector sees only that model.

```mermaid
flowchart LR
    Config["Config file<br/>.mcp.json, Claude Desktop"] --> Collector
    Manifest["Saved tools/list JSON"] --> Collector
    Live["Live server<br/>stdio or streamable HTTP"] -. "only when asked" .-> Collector
    Collector --> Model["Normalized model"]
    Lock[("lintmark.lock")] --> Engine
    Model --> Engine["Rule engine<br/>R001 to R008"]
    Engine --> Findings
    Findings --> Reporters["Reporters<br/>terminal, JSON, SARIF"]
    Reporters --> Exit["Exit code<br/>from --fail-on"]
```

**Components**

- **Collector.** The only component that reads files, starts processes or opens connections, and the only one that knows the MCP protocol. Static collection parses files. Live collection is a separate path that runs only when the user asks, which is how guarantee 1 is enforced. It redacts secret values as it builds the model (guarantee 6), and it fails the scan when an input cannot be read or a server cannot be reached (guarantee 2).
- **Rule engine.** Pure functions from the model, and the pin file for R003, to findings. Rules are compiled into the binary, so a rule set can never be missing at run time (guarantee 2). Text rules read both the raw description and a normalized view of it, so text hidden with look-alike or invisible characters is still matched.
- **Reporters.** Turn findings into terminal text, JSON or SARIF. They sort findings in a fixed order and write no timestamps (guarantee 3), and they escape evidence (guarantee 4).
- **Pin file.** `lintmark.lock` is written by an explicit command and read by R003. It is never updated as a side effect of a scan.

**Entities**

- **Server:** a name, where it was declared (file and position), and its transport: for stdio, the command, arguments and the names of its environment variables; for HTTP, the URL without credentials. Values of secrets are never stored.
- **Tool:** name, description, input schema and annotations, exactly as the server declared them.
- **Prompt, resource and server instructions:** recorded in the model and the pin file; no `v1.0.0` rule reads them.
- **Finding:** rule id, severity, the server and tool it concerns, escaped evidence, a fix, and a location. The location is always a file in the user's repository: the config entry that declares the server, or the manifest file. GitHub code scanning needs that path, so a finding from a live server points at the config entry it was started from.
- **Pin entry:** per server and per tool, one hash for each part of the definition (name, description, input schema, annotations), computed over a canonical form. Hashes only, never the text.
- **Suppression:** a rule id, what it applies to, and a justification, which must not be empty.

## Non-Goals for `v1.0.0`

Things a reader might expect from a tool in this space that Lintmark does not do.

- **A runtime proxy or firewall.** Lintmark checks definitions before a server is connected. Enforcement at request time belongs in an AI gateway.
- **Judging whether a server's purpose is legitimate.** It reports what the definitions say and allow, not whether the server should exist.
- **Model-based classification.** No rule calls a model, local or hosted.
- **A sandbox.** Lintmark does not isolate a server it starts in live mode. Live scans of untrusted servers belong in a container with no secrets and no network beyond the server, and the documentation says so.
- **Scanning a server's source code or its dependencies for vulnerabilities.** Lintmark reads what a server declares, not how it is implemented.
- **Scanning agent skill files.**
- **Finding every MCP config on a machine.** Lintmark scans the inputs it is given.
- **A hosted service, a dashboard or an account.**
