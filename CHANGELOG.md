# Change log

Every release lists the checks it adds, and every check it moves between the default set and the audit set (`CONTRIBUTING.md`, section 6). The release workflow copies the section for its version into the GitHub Release.

## 0.2.0

Lintmark now checks saved tool definitions across multiple MCP servers, writes deterministic JSON and can fail a CI job on findings at or above a severity threshold.

**Upgrading from 0.1.0** — Update scripts that treat exit code `1` as an incomplete scan. Incomplete scans now exit with `3`, even when there are findings. Exit code `1` means a complete scan met the threshold set by `--fail-on`. Without a threshold, a complete scan still exits with `0`. Invalid command lines exit with `2`.

- Repeat `--tools-list SERVER FILE` with distinct, nonblank server names to compare tools. Cross-server findings name both servers. With definitions from only one server, the report explains why R002 could not run.
- Use `--format json` for a machine-readable report with per-server scores, rule status, findings and reasons for incomplete scans. The default output remains the terminal report.
- Use `--fail-on low`, `--fail-on medium` or `--fail-on high` with either format. Audit checks contribute to the exit code only when you pass `--audit`.

Five new rules add 15 checks. The default and audit sets for R001 are unchanged.

| Rule | Severity | Default checks | Additional checks with `--audit` |
| :--- | :--- | :--- | :--- |
| R002 Cross-tool shadowing | High | `tool-reference`, `tool-precedence` | `ambiguous-name` |
| R004 Over-broad capability | Medium | `any-command` | `any-path`, `any-url` |
| R005 Weak input schema | Medium | `untyped-property`, `open-additional-properties` | `no-required`, `unbounded-path-or-command` |
| R006 Sensitive parameters | Medium | `credential`, `conversation-history` | — |
| R008 Metadata quality | Low | `missing-description`, `duplicate-name`, `overlong-description` | — |

## 0.1.0

The first release: a scan of one saved `tools/list` response, with one rule and a terminal report.

- `lintmark --tools-list <SERVER> <FILE>` scans the saved `tools/list` response in `FILE` as the tool definitions of the server `SERVER`. It starts no process and opens no connection.
- New rule R001, hidden instructions, with eight checks:
  - In the default set: `zero-width-character`, `bidi-control`, `tag-character`, `hidden-comment`, `concealment`, `instruction-override` and `secret-file`. Each made no finding on a corpus of 15 public servers' definitions.
  - In the audit set, which `--audit` adds: `tool-precedence`. It made two findings on that corpus, and a reviewer would act on neither.
- The terminal report gives each finding's rule, check, quoted evidence, fix and position, and says for each server which rules were evaluated and which were not, with the reason. Text from the input is printed escaped, so that a description cannot send a terminal escape sequence or a CI log command.
- Exit status 1 means the scan is incomplete: the input could not be read or parsed, or no rule was evaluated. A complete scan exits 0, whatever it found.
- Binaries for macOS, Windows and statically linked Linux, on x86-64 and ARM64, with checksums and GitHub attestations, and the crate on crates.io.
