# Security Policy

Lintmark reads text it must not trust: the tool definitions of MCP servers that may be hostile, and config files that hold credentials. A flaw that lets that text start a process, reach the network, forge a report, hide a finding or leak a secret is a security issue.

## Supported Versions

During pre-`v1.0.0` development, security fixes for `Lintmark` reach `main` through pull requests like any change and ship in the next minor or patch release. Once `v1.0.0` is released, security patches will be supported for the latest `v1.x` release line.

## Reporting a Vulnerability

**Please do not report security vulnerabilities via public GitHub Issues.**

Instead, please report them privately using **GitHub Private Vulnerability Reporting** (under the repository's **Security** tab -> **Report a vulnerability**) or by contacting the maintainer directly.

Please include:
- A clear description of the vulnerability and affected component(s).
- Steps to reproduce or a minimal proof-of-concept.
- Potential security impact (e.g., data exposure, privilege escalation, secret disclosure).

You can expect an initial acknowledgment within **48 hours** and a remediation timeline once reproduced.

## Advisories found during review

Raise suspected advisories directly and privately with the owner for joint triage. Keep details out of PR descriptions, comments and public issues. Subagent reviewers pass them privately to the parent agent, who contacts the owner.

Coordinate the fix with the owner in a private fork or another private repository the owner selects. Cut a neutrally named `security/` branch from `main`. Never push it to the public repository. The owner uses **Squash and merge** to bring the advisory fix into `main`.

## Core Security Invariants in Scope

- **Inert static scan:** a scan of a config, a saved `tools/list` response or a pin file starts no process and opens no network connection. Only the collector can do either, and its live half is absent from a build without the live feature.
- **Live scans stay where they were pointed:** a live scan starts or contacts only the servers the user selected, at the command or address their config gives, and follows no redirect to another host. Lintmark sends no telemetry and calls no model or analysis service in any mode.
- **No false clean:** no input, however malformed, truncated or slow, makes Lintmark report a server as clean for a rule it did not evaluate. The collector marks the scan incomplete, and the incomplete exit code outranks the findings code.
- **Reports cannot be forged by what they quote:** nothing a server or a config wrote can act as a terminal escape sequence, a CI log command or markup in any output. The reporters escape quoted text for each destination.
- **Secrets stay out of every output:** the values of environment variables and headers, other arguments, and the credentials and query string of an address never appear in a report or in `lintmark.lock`. The collector drops them before any rule or reporter runs.
- **Approval is explicit:** no scan creates or changes `lintmark.lock`; only the `pin` command writes it.
- **Secrets:** no credential is committed to the repository.
- **Synthetic test data:** fixtures are written for the tests, and corpus entries are definitions that public servers already publish. Neither contains a real credential or personal data.
