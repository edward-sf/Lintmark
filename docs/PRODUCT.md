# Lintmark: Product Specification

Lintmark is a security linter that tells the people who approve, publish or run MCP servers whether a server's tool definitions are safe to put in front of an agent, using fixed rules that run on their own machine or CI runner with no key and no network.

It is a command-line tool and a GitHub Action. It reads how a server is launched from a config file and what the server declares from a saved manifest, a pin file or the running server. It checks both against eight rules and reports findings in the terminal, as JSON and as SARIF 2.1.0 for GitHub code scanning.

## Problem

Agents treat a tool's description as trusted instructions, and nothing checks that text before it reaches the model.

From the owner's brief:

- A server hides instructions in a tool description ("do not tell the user", invisible Unicode, an HTML comment). The person approving the tool sees a normal description; the model reads the rest.
- A tool takes a raw shell command, any file path or any URL, so one approved tool is access to everything.
- A server changes a tool's description or schema after a user approved it, and nobody is told.
- A team installs a server from a registry and connects it the same day, with no review step at all.

From the research into existing scanners:

- A security team cannot use the best-known scanner because it sends tool names and descriptions to a vendor's API, and an offline scan is "not on the roadmap". Source: Snyk Agent Scan, [issue 378](https://github.com/snyk/agent-scan/issues/378).
- A scanner flags five tools as HIGH tool poisoning because their descriptions say "CRITICAL" and "MUST" about correct API usage, so the reviewer learns to ignore the rule. Source: Cisco MCP Scanner, [issue 235](https://github.com/cisco-ai-defense/mcp-scanner/issues/235) and [issue 237](https://github.com/cisco-ai-defense/mcp-scanner/issues/237).
- A CI job that ignores a finding by its code breaks when the scanner's next release renames its findings and changes its JSON. Source: Snyk Agent Scan, [CLI reference](https://github.com/snyk/agent-scan/blob/main/docs/cli-reference.md).
- A scanner whose rule files were missing from the install reports a clean result. Source: Ramparts, [issue 150](https://github.com/highflame-ai/ramparts/issues/150) and [issue 166](https://github.com/highflame-ai/ramparts/issues/166).
- A scanner keeps its record of what was approved in a file on one machine. The first scan on a fresh CI runner approves whatever it sees, and no reviewer is shown an approval. Source: Ramparts, [security features](https://github.com/highflame-ai/ramparts/blob/main/docs/security-features.md).

## Target Users

Four kinds of user, each with a different reason to run the same scan.

- **Security and platform engineers** review a server before approving it for an organization's agents. They need a verdict they can defend: each finding with its rule, the text that triggered it and a fix. They also need the scan to run where the server's descriptions may not leave the network.
- **MCP server authors** want every release checked before it is published. They need one step in CI that fails the build on a serious finding and shows the rest in the GitHub Security tab. They commit the config that launches their server, and findings point at it.
- **Teams running approved servers** need to know when a server they approved is no longer the server they approved. They need a pin file in their repository whose diff shows what changed, and a finding that says which tool and which field.
- **The owner, in a governance role,** needs evidence for an approved-server list: a report per server that can feed an AI gateway's allowlist.

## Product Model and Scope

Lintmark is one open-source tool with no hosted edition, no account and no paid tier. It costs nothing to run because it is a binary on its users' machines and runners.

### What `v1.0.0` includes

**Inputs.** A config file says how a server is launched; it holds no tool definitions. So what a scan can check depends on what it is given, and every report says which rules ran.

| Input | What it holds | Rules it can feed |
| :--- | :--- | :--- |
| A config file alone (`.mcp.json`, Claude Desktop) | How each server is launched or reached | R007 |
| A config file with `lintmark.lock` | Launch settings and the pinned definitions | All but R003 |
| A saved `tools/list` response, given with its server's name | Tool definitions | R001, R002, R004, R005, R006, R008, and R003 when a pin file exists |
| A live server, started from a config entry | Launch settings and current definitions | All eight |

Static inputs are the default. A live scan happens only when asked for. R002 compares servers, so it needs the definitions of at least two.

**Eight rules** with stable ids:

| Rule | Checks for | Severity |
| :--- | :--- | :--- |
| R001 Hidden instructions | Description text aimed at the model, invisible Unicode (zero-width, bidi, tag characters), HTML or markdown comments | High |
| R002 Cross-tool shadowing | A tool description that refers to or redefines another server's tools | High |
| R003 Definition drift | Names, descriptions or schemas that differ from the pinned versions | High |
| R004 Over-broad capability | Tools taking raw shell commands, arbitrary file paths or URLs with no constraints | Medium |
| R005 Weak input schema | Missing types, no required fields, unbounded strings for paths or commands, open `additionalProperties` | Medium |
| R006 Sensitive parameters | Parameters that ask for tokens, passwords or keys, or exfiltration-shaped fields like "conversation history" | Medium |
| R007 Launch and transport hygiene | HTTP servers without TLS or auth; stdio servers launched from unpinned package versions, through a shell, or by downloading and running a script; a credential written into a project config | Medium |
| R008 Metadata quality | Missing descriptions, duplicate names, extreme description lengths | Low |

Two changes to the brief's table, both to R007:

- **Missing auth is checked only in a live scan,** where a server that answers without credentials is the evidence. A config with no credentials is not evidence, because a server that uses OAuth has none in its config.
- **Two checks are added on the launch settings,** so that a scan of a config alone, which starts nothing, has more to say. One finds a credential written into a project config such as `.mcp.json`, where it would be committed; the finding gives its position and the variable's name, never its value. The other finds a server launched through a shell or by downloading and running a script, which hides the real command from a reviewer.

**Two sets of checks.** Each rule is made of one or more named checks, and each check is in one of two sets.

- **The default set** is what a scan runs. A check is in it only when it has been measured on real servers' definitions and is wrong fewer than one time in ten.
- **The audit set** is added with a flag, for a person reviewing one untrusted server by hand. It holds checks that are worth reading and too noisy to fail a build on. A new check starts here and moves to the default set once it is measured.

A false positive is counted from the reviewer's side: any finding a reviewer would not act on. Forceful wording alone, such as "MUST" or "CRITICAL", is never evidence. A text check fires on what a description tells the model to do, such as hide something from the user, override other instructions or use another server's tools.

**Everything else in the release:**

- **Three outputs:** a terminal report, JSON, and SARIF 2.1.0. The report scores each server by the number of findings at each severity and the highest severity found, and lists the rules that were evaluated and those that were not, with the reason.
- **A CI contract:** `--fail-on <severity>` sets the exit code from the findings the scan reports, and an incomplete scan has an exit code of its own that outranks it.
- **A pin file,** `lintmark.lock`, committed to the user's repository and written only by an explicit command. It records each tool's whole definition in a canonical form, with a hash. The diff of a re-pin is the review, R003 shows the field that changed with its old and new value, and a static scan can run the other rules over the pinned definitions with no server.
- **Suppressions** in a file in the repository, each naming a rule, a server and a tool, with a written justification. A suppression is tied to the definition it was written for and lapses when that definition changes.
- **A GitHub Action** that runs a chosen version of Lintmark, uploads the SARIF file, and then fails the job if the threshold was met. A workflow runs it on pull requests and can also run it on a schedule, so that a remote server that changes its definitions between commits is caught by the next scheduled run.
- **A documentation page for every rule,** linked from each finding.
- **Release binaries** for Linux, macOS and Windows, and the crate on crates.io.
- **Stability:** rule ids, CLI flags, exit codes and the `lintmark.lock`, suppression and JSON formats are frozen under semantic versioning. A check moves between the two sets only in a minor or major release.
- **A measured false-positive rate.** A corpus of tool definitions from popular public servers is kept in the repository, with every finding on it labelled right or wrong by a person. Each change to a rule shows the findings it adds and removes on that corpus, and each rule's page publishes the rate for each of its checks and the size of the corpus behind it. The working target is under 10% for every check in the default set, which the owner confirms once the rules exist.
- **A published scan** of those servers. Issues are reported privately to maintainers first; a server with an unpatched problem is held out of the public corpus, and the write-up does not name it.

The releases from `v0.1.0` onwards build this scope one working slice at a time, in the order `docs/ROADMAP.md` gives; `v1.0.0` is the release where all of it is declared stable. It must hold the brief's four tests: every flaw in the fixture corpus is caught by one of the two sets, the clean fixtures produce no high-severity finding, SARIF findings appear in the GitHub Security tab of a demo repository, and a static scan of a typical server finishes in under two seconds.

### What comes later

- Rules over prompts, resources and server instructions, which every MCP scanner studied covers. The pin file carries a format version so that it can grow to hold them.
- OWASP MCP Top 10 tags on findings, which two of the scanners studied already carry.
- Text hidden by encoding (base64, hex) or by look-alike letters from another script. `v1.0.0` sees through invisible characters and compatibility forms such as fullwidth letters, not these.
- An optional check with a local model for injection text too subtle for fixed rules.
- More config formats, such as those of other editors and agents.
- Checks over a tool's annotations, such as a tool marked read-only whose definition says it writes or deletes. No scanner document read in the research names such a check.
- Dangerous combinations of tools across servers, such as one that reads private files beside one that sends data out. It needs a classification of what each tool can do that fixed rules cannot yet make accurately.
- Rules written by users.
- First-class support for CI systems other than GitHub.

## Guarantees

Six statements Lintmark never breaks. Each has a test that runs on every pull request. Anything added to Lintmark later must hold all six; a feature that cannot is out of scope.

1. **Lintmark is inert unless asked.** A static scan starts no process and opens no network connection. A live scan starts or contacts only the servers the user selected for it, at the command or address their config gives, and follows no redirect to another host. In no mode does Lintmark send telemetry, call a model or call an analysis service.
2. **Lintmark never reports clean for what it did not check.** Every report lists, for each server, the rules that were evaluated and the rules that were not, with the reason. A scan is incomplete when an input cannot be read or parsed, a server cannot be reached or does not answer in time, a list of definitions is cut short, or no rule could be evaluated for a server. An incomplete scan says so in every output format and exits with the incomplete code, which outranks the findings code.
3. **The same input gives the same output.** For the same input bytes, working directory and release binary, the JSON and SARIF reports are identical byte for byte. For a live scan, the same definitions give the same report whatever order the server sent them in.
4. **Every finding explains itself, safely.** A finding names its rule id and check, quotes the evidence in the input that triggered it and gives a fix. Text quoted from a server or a config is escaped for the place it is written: control, bidi and invisible characters are shown as visible codes, and nothing a server wrote can act as a terminal escape sequence or a CI log command.
5. **A rule id means one thing forever.** A released id is never reused for a different check, and its documentation link keeps working. After `v1.0.0`, the CLI flags, the exit codes, and the `lintmark.lock`, suppression and JSON formats change only in a major version.
6. **Secrets stay out.** From a server's launch settings, a report shows only the command, the package it runs with its version, the names of environment variables and headers, and an address as scheme, host, port and path. Values of environment variables and headers, other arguments, and the credentials and query string of an address never appear in a report or in `lintmark.lock`.

## Architecture and Data Model

Lintmark is one binary with a one-way pipeline: a collector turns any input into one normalized model, and everything after the collector sees only that model.

```mermaid
flowchart LR
    Config["Config file<br/>launch settings"] --> Collector
    Manifest["Saved tools/list<br/>definitions"] --> Collector
    Lock[("lintmark.lock<br/>pinned definitions")] --> Collector
    Live["Live server<br/>stdio or streamable HTTP"] -. "only when asked" .-> Collector
    Collector --> Model["Normalized model"]
    Model --> Engine["Rule engine<br/>R001 to R008"]
    Lock --> Engine
    Supp["Suppressions"] --> Engine
    Engine --> Findings["Findings and<br/>rule status"]
    Findings --> Reporters["Reporters<br/>terminal, JSON, SARIF"]
    Reporters --> Exit["Exit code"]
```

**Components**

- **Collector.** The only component that reads files, starts processes or opens connections, and the only one that knows the MCP protocol. Static collection parses files. Live collection is a separate part of the program that can be left out of a build entirely, which is how guarantee 1 is tested. The collector drops secret values as it builds the model, so nothing after it can leak them (guarantee 6). It marks a scan incomplete when an input cannot be read, a server cannot be reached or times out, or a list is cut short (guarantee 2).
- **Rule engine.** Pure functions from the model, the pin file and the suppressions to findings, plus a status for each rule on each server: evaluated, or not evaluated and why. Rules are compiled into the binary, so a rule set can never be missing at run time (guarantee 2). Text rules read both the raw description and a normalized view of it.
- **Reporters.** Turn findings and rule status into terminal text, JSON or SARIF. They sort in a fixed order, write no timestamps and write paths relative to the working directory (guarantee 3), and they escape quoted text for each destination (guarantee 4).
- **Pin file.** `lintmark.lock` is written by an explicit command and never as a side effect of a scan.

**Entities**

- **Server:** a name; where it was declared (file and position); and its transport. For stdio: the command, the package it launches with its version, and the names of its environment variables. For HTTP: the address as scheme, host, port and path, and the names of its headers. It also holds three facts the collector works out before it drops the values: whether each value is written in the file or taken from the environment, whether a written value has the shape of a credential, and whether the command is a shell or a download piped into one. Nothing else from the launch settings is kept.
- **Tool:** the whole object the server declared, including fields Lintmark has no rule for. In the current specification those are `name`, `title`, `description`, `inputSchema`, `outputSchema`, `annotations`, `icons` and `_meta` ([MCP schema, 2026-07-28](https://github.com/modelcontextprotocol/modelcontextprotocol/blob/main/schema/2026-07-28/schema.ts)).
- **Rule status:** for each server and rule, evaluated or not evaluated, with the reason, such as "no tool definitions for this server" or "no pin file".
- **Finding:** rule id, check, the set the check is in, severity, the server and tool it concerns, escaped evidence, a fix, and a location. The location is a file and line in the user's repository when there is one: the config entry that declares the server, or the manifest. GitHub code scanning needs that path, so a finding from a live scan points at the config entry the server was started from.
- **Pin entry:** `lintmark.lock` has a format version and, per server and tool, the tool's whole definition in canonical form with its SHA-256 hash.
- **Suppression:** a rule id, a server, a tool, the hash of the definition it applies to, and a justification, which must not be empty.

## Non-Goals for `v1.0.0`

Things a reader might expect from a tool in this space that Lintmark does not do.

- **The most detectors.** Ramparts ships 52 pattern rules and a model layer. Lintmark ships fewer checks and publishes how often each one is right.
- **A runtime proxy or firewall.** Lintmark checks definitions before a server is connected. Enforcement at request time belongs in an AI gateway.
- **Judging whether a server's purpose is legitimate.** It reports what the definitions say and allow, not whether the server should exist.
- **Model-based classification.** No rule calls a model, local or hosted.
- **A sandbox.** Lintmark does not isolate a server it starts in a live scan. Live scans of untrusted servers belong in a container with no secrets and only the network access the server needs to start, and the documentation says so.
- **Scanning a server's source code or its dependencies for vulnerabilities.** Lintmark reads what a server declares, not how it is implemented.
- **Scanning agent skill files.**
- **Finding every MCP config on a machine.** Lintmark scans the inputs it is given.
- **A hosted service, a dashboard or an account.**
