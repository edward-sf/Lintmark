# Change log

Every release lists the checks it adds, and every check it moves between the default set and the audit set (`CONTRIBUTING.md`, section 6). The release workflow copies the section for its version into the GitHub Release.

## 0.1.0

The first release: a scan of one saved `tools/list` response, with one rule and a terminal report.

- `lintmark --tools-list <SERVER> <FILE>` scans the saved `tools/list` response in `FILE` as the tool definitions of the server `SERVER`. It starts no process and opens no connection.
- New rule R001, hidden instructions, with eight checks:
  - In the default set: `zero-width-character`, `bidi-control`, `tag-character`, `hidden-comment`, `concealment`, `instruction-override` and `secret-file`. Each made no finding on a corpus of 15 public servers' definitions.
  - In the audit set, which `--audit` adds: `tool-precedence`. It made two findings on that corpus, and a reviewer would act on neither.
- The terminal report gives each finding's rule, check, quoted evidence, fix and position, and says for each server which rules were evaluated and which were not, with the reason. Text from the input is printed escaped, so that a description cannot send a terminal escape sequence or a CI log command.
- Exit status 1 means the scan is incomplete: the input could not be read or parsed, or no rule was evaluated. A complete scan exits 0, whatever it found.
- Binaries for macOS, Windows and statically linked Linux, on x86-64 and ARM64, with checksums and GitHub attestations, and the crate on crates.io.
