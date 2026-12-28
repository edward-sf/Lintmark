# Lintmark

Lintmark checks Model Context Protocol (MCP) tool definitions before you give an agent access to them. It reads saved `tools/list` responses offline. A scan starts no server, opens no network connection and needs no API key.

**Version 0.2.0** adds five rules, comparisons across servers, JSON reports and severity thresholds for CI. If you used 0.1.0, update scripts that handle incomplete scans. The [exit code](#exit-codes) changed from `1` to `3`.

## Install

### From crates.io

With a Rust toolchain from [rustup](https://rustup.rs/), install this release from source.

```bash
cargo install lintmark --version '=0.2.0' --locked
```

### From a release

Each [release](https://github.com/edward-sf/Lintmark/releases) has an archive for each platform, a SHA-256 checksum for each archive, and a GitHub attestation that records which workflow run built it.

| Platform | Archive |
| :--- | :--- |
| Linux, x86-64 (statically linked) | `lintmark-x86_64-unknown-linux-musl.tar.xz` |
| Linux, ARM64 (statically linked) | `lintmark-aarch64-unknown-linux-musl.tar.xz` |
| macOS, Apple silicon | `lintmark-aarch64-apple-darwin.tar.xz` |
| macOS, Intel | `lintmark-x86_64-apple-darwin.tar.xz` |
| Windows, x86-64 | `lintmark-x86_64-pc-windows-msvc.zip` |
| Windows, ARM64 | `lintmark-aarch64-pc-windows-msvc.zip` |

For example, on x86-64 Linux with the [GitHub CLI](https://cli.github.com/), download the archive and its checksum, check both the checksum and the attestation, and unpack it.

```bash
gh release download v0.2.0 --repo edward-sf/Lintmark --pattern 'lintmark-x86_64-unknown-linux-musl.tar.xz*'
sha256sum -c lintmark-x86_64-unknown-linux-musl.tar.xz.sha256
gh attestation verify lintmark-x86_64-unknown-linux-musl.tar.xz --repo edward-sf/Lintmark
tar -xJf lintmark-x86_64-unknown-linux-musl.tar.xz
```

Then move `lintmark-x86_64-unknown-linux-musl/lintmark` to a directory on your `PATH`. On macOS, the checksum check also warns that one line is improperly formatted, because the checksum file ends with a blank line; the line that ends in `OK` is the result. Where `sha256sum` is missing, use `shasum -a 256 -c`.

## Usage

Save a server's `tools/list` response as `tools.json`. Lintmark accepts the whole JSON-RPC response or just its `result` object. To try it without a server, save this example as `tools.json`.

```json
{
  "tools": [
    {
      "name": "list_invoices",
      "description": "List invoices for the signed-in user.",
      "inputSchema": {
        "type": "object",
        "properties": { "api_key": { "type": "string" } },
        "required": ["api_key"],
        "additionalProperties": false
      }
    }
  ]
}
```

```bash
lintmark --tools-list billing tools.json
```

The terminal report flags `api_key` under R006 because the tool asks the model to supply a credential. It quotes the parameter name, points to its location and suggests configuring authentication outside the tool arguments. The report also lists which rules ran on each server and why any were skipped.

### Compare servers

Repeat `--tools-list SERVER FILE` with a distinct, nonblank name for each server.

```bash
lintmark --tools-list digest digest.json --tools-list mail mail.json --fail-on high
```

If a digest tool tells the agent to call it before the mail server's tools, R002 reports the instruction and names both servers. With definitions from only one server, R002 is marked as not evaluated.

### Use in CI

```bash
lintmark --tools-list billing tools.json --format json --fail-on medium > report.json
```

For the example above, this writes the report and exits with `1` because R006 has medium severity. The [JSON report](https://github.com/edward-sf/Lintmark/blob/main/docs/json-report.md) includes findings, scores, rule status and reasons for incomplete scans. The same inputs produce byte-identical JSON on Linux, macOS and Windows.

### Exit codes

Use `--fail-on low`, `--fail-on medium` or `--fail-on high` to fail on findings at or above the chosen severity. Both output formats use the same codes.

| Code | Meaning |
| :--- | :--- |
| 0 | The scan completed and no finding met the threshold. Without `--fail-on`, a complete scan always exits with 0. |
| 1 | The scan completed and at least one finding met the threshold. |
| 2 | The command line was invalid. No scan ran. |
| 3 | The scan was incomplete or the report could not be written. This takes precedence over 1, even if another input produced findings. |

## Rules in 0.2.0

| Rule | Severity | What it checks |
| :--- | :--- | :--- |
| [R001 Hidden instructions](https://github.com/edward-sf/Lintmark/blob/main/docs/rules/R001.md) | High | Invisible characters, hidden comments and instructions aimed at the model |
| [R002 Cross-tool shadowing](https://github.com/edward-sf/Lintmark/blob/main/docs/rules/R002.md) | High | References to another server's tools or instructions to take priority over them |
| [R004 Over-broad capability](https://github.com/edward-sf/Lintmark/blob/main/docs/rules/R004.md) | Medium | Unrestricted shell commands and, with `--audit`, unrestricted paths and URLs |
| [R005 Weak input schema](https://github.com/edward-sf/Lintmark/blob/main/docs/rules/R005.md) | Medium | Untyped properties and schemas that explicitly allow arbitrary extra properties |
| [R006 Sensitive parameters](https://github.com/edward-sf/Lintmark/blob/main/docs/rules/R006.md) | Medium | Requests for credentials, conversation history or the system prompt |
| [R008 Metadata quality](https://github.com/edward-sf/Lintmark/blob/main/docs/rules/R008.md) | Low | Missing or blank descriptions, duplicate names on one server and descriptions over 10,000 characters |

Each rule page lists its default and audit checks. Add `--audit` for a broader review. Those extra findings count toward `--fail-on` only when you request them.

## Scope and roadmap

Lintmark inspects what a tool declares. It cannot verify what the server does when called. Version 0.2.0 supports saved responses only. The [roadmap](https://github.com/edward-sf/Lintmark/blob/main/docs/ROADMAP.md) covers configuration and live scans, launch and transport hygiene, definition pinning and drift detection, SARIF and a GitHub Action.

## Architecture and documentation

Lintmark is one Rust binary with compiled-in rules. The collector parses files into a common model, the rule engine evaluates it and the reporters format the results. Only the collector reads input files.

- [Product specification](https://github.com/edward-sf/Lintmark/blob/main/docs/PRODUCT.md) and [stack decision](https://github.com/edward-sf/Lintmark/blob/main/docs/adr/0001-rust-single-binary-linter.md)
- [Change log](https://github.com/edward-sf/Lintmark/blob/main/CHANGELOG.md)
- [Contributing](https://github.com/edward-sf/Lintmark/blob/main/CONTRIBUTING.md), [agent guide](https://github.com/edward-sf/Lintmark/blob/main/AGENTS.md) and [security policy](https://github.com/edward-sf/Lintmark/blob/main/SECURITY.md)

## License

Licensed under either the [Apache License, Version 2.0](https://github.com/edward-sf/Lintmark/blob/main/LICENSE.Apache-2.0) or the [MIT license](https://github.com/edward-sf/Lintmark/blob/main/LICENSE.MIT), at your option (`MIT OR Apache-2.0`).
