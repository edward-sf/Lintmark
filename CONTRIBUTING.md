# Contributing & DevOps Conventions

Welcome to `Lintmark`! This document establishes the repository workflow, branch naming, commit conventions, and branch protection standards used to take `Lintmark` cleanly to `v1.0.0` and beyond.

---

## 1. Branch Protection (`main`)

Only the repository owner merges into `main`. Leave reviewed PRs for the owner and keep auto-merge off. The repository settings and **Protect main** ruleset must support the following workflow.

- **Pull Requests required:** Direct pushes to `main` are blocked; every change lands via a PR.
- **Merge methods.** Enable merge commits and squash merging and leave linear history off. The owner uses **Create a merge commit** for epic PRs and **Squash and merge** for security advisory fixes.
- **Force pushes & deletions blocked:** `main` cannot be force-pushed or deleted.
- **Required status checks:** `PR Conventions`, `Secret scan`, and the nine checks of the `CI` workflow: `Format`, `Lint`, `Test (Linux)`, `Test (macOS)`, `Test (Windows)`, `Build`, `Audit`, `Package` and `Release workflow`. CodeQL analyses the Rust code and the workflow files on every pull request and reports to the Security tab; it is not a required check.
- **Conversation resolution:** All PR review threads must be resolved prior to merge.
- **Auto-delete head branches:** Merged PR branches are deleted automatically on GitHub.

---

## 2. Branches and PR targets

| Work | Cut from and target | Head branch |
| :--- | :--- | :--- |
| One roadmap epic | Latest `main` | `epic/**`, preferably `epic/<epic-number>-<short-kebab-summary>` |
| One task | Latest tip of its parent epic | `<type>/<issue-number>-<short-kebab-summary>` |
| Small standalone docs or maintenance change without an issue | `main` | `docs/`, `chore/` or `ci/` plus an unnumbered summary |
| Private advisory fix agreed with the owner | `main` | `security/<neutral-summary>` in a private fork or other owner-approved private repository |

Use lowercase names. Dotted version numbers are allowed in summaries. For example, cut `epic/10-rule-set-and-ci-contract` from `main`. Cut `feat/12-detect-sensitive-parameters` from that epic and open its PR back to the same epic. Land tasks through PRs. The epic PR brings the integrated changes back to `main`.

The `PR Conventions` check validates branch names and the kind of target. Verify the actual parent issue when choosing the epic. CI, CodeQL and secret scanning run on PRs to and pushes on both `main` and `epic/**`.

### Allowed Prefixes (`<type>`)

| Prefix | Purpose |
| :--- | :--- |
| `feat/` | New user-facing feature or capability |
| `fix/` | Bug fix |
| `docs/` | Documentation-only changes |
| `chore/` | Tooling, dependencies, repo hygiene |
| `refactor/` | Code restructuring without behavior change |
| `test/` | Adding or improving tests / fixtures |
| `ci/` | GitHub Actions and automation workflows |
| `perf/` | Performance and throughput improvements |
| `security/` | Numbered hardening tasks or unnumbered private advisory fixes |
| `release/` | Release preparation branches |

> Automated dependency branches (`dependabot/*`, `renovate/*`) are exempt from the branch check. The title check still applies.

**Examples:**

- `chore/2-scaffold-rust-package-and-ci`: the scaffold sub-issue
- `test/3-build-fixture-corpus`: the sub-issue "Build the fixture corpus of flawed and clean definitions"
- `feat/6-detect-hidden-instructions`: the sub-issue "Detect hidden instructions (R001)"
- `fix/63-keep-emoji-joiners-out-of-r001`: a bug fix with its own issue, here a false-positive report
- `docs/state-supported-mcp-revisions`: a documentation change with no sub-issue; its pull request closes no issue
- `release/47-publish-v1.0.0`: the release sub-issue "Publish v1.0.0"

---

## 3. Commit Messages & PR Titles (Conventional Commits)

PR titles and squash commit messages must follow [Conventional Commits](https://www.conventionalcommits.org/):

```text
<type>(<optional-scope>): <concise imperative summary>
```

Allowed types: `feat`, `fix`, `docs`, `chore`, `refactor`, `test`, `ci`, `perf`, `security`, `build`, `revert`.
Use `!` before `:` (e.g., `feat(api)!: ...`) for breaking changes.

> **Enforced automatically:** The `PR Conventions` GitHub Actions workflow validates both the branch name and PR title on every pull request.

**Examples:**

- `feat(rules): detect hidden instructions in tool descriptions`
- `fix(collector): mark a truncated tools/list file as an incomplete scan`
- `test(corpus): add near misses for forceful but harmless descriptions`
- `docs: add the product specification and the roadmap to v1.0.0`
- `ci: run the format check, clippy and the tests on every pull request`
- `feat(pinning)!: write format version 2 of lintmark.lock`

---

## 4. Issue & Milestone Workflow

All pre-GA work is tracked under the single **`v1.0.0`** GitHub Milestone:

- **`[v0.N.0]` Parent Issues (`epic`):** Track each vertical release phase and its exit criteria.
- **Sub-Issues:** Linked natively under their parent phase issue.
- **Task PRs.** Keep one sub-issue per branch and PR. Use `Refs #<task>` on each PR to the epic. [GitHub interprets closing keywords only on PRs targeting the default branch](https://docs.github.com/en/issues/tracking-your-work-with-issues/using-issues/linking-a-pull-request-to-an-issue).
- **Epic PRs.** List the included task PRs. Use a separate `Closes #<number>` for each completed task and for the epic once its exit criteria are met. Use `Refs` for unfinished work.
- **Labels and milestone.** Copy the linked task or epic's `area:*` labels and milestone. If the issue lacks area labels or the PR has no issue, use the affected areas and the applicable milestone. Standalone maintenance and documentation PRs close no issue.

### Review and triage

Match the implementation model to the task's complexity and risk. Use a smaller model for routine changes and a more capable one for work that crosses components or affects security guarantees.

- **Every task PR** needs an independent subagent review of the full diff against its parent epic.
- **Every epic PR** needs a fresh subagent review of the settled diff against current `main` after the task PRs have landed. Check interactions across tasks and the epic's exit criteria. Re-review subsequent changes before handing off to the owner.
- **The parent agent** triages findings from both reviews. Fix and verify **Fix now** and **Major** findings in the current PR. Open or link issues for remaining actionable findings under the appropriate epic or in the backlog. Record the review outcome and follow-up links on the PR.
- **Suspected security advisories** go directly and privately to the owner for joint triage. Reviewers report them privately to the parent agent. Omit them from PR comments, summaries and public issues. Follow [the security policy](SECURITY.md).

---

## 5. Pull Request Checklist

Before requesting review or merging a PR, verify:

1. Branch name, PR target and title pass `PR Conventions`. The base matches the intended parent.
2. Issue references, labels and milestone follow section 4. Complete the applicable review and triage before merge.
3. Tests cover both happy paths and failure/edge cases, and the checks pass locally:

   ```bash
   cargo fmt --check
   cargo clippy --all-targets --locked -- --deny warnings
   cargo test --locked
   cargo build --release --locked
   cargo audit --deny warnings
   cargo package --locked
   ```

   `cargo audit` needs a one-time `cargo install cargo-audit --locked`, and `cargo package` needs the changes committed first. Cargo is the only task runner: from a fresh clone, `cargo run -- --help` builds and runs Lintmark, and `rustup` installs the toolchain pinned in `rust-toolchain.toml`. Building and testing need no secret (see `.env.example`).

4. **Lintmark invariants** (when the change touches application code):
   - A static scan still starts no process and opens no connection, and network or process code exists only in the live collector (`AGENTS.md` invariant 1).
   - Every new failure path ends in an incomplete scan or a rule marked not evaluated, never in an empty list of findings (invariant 2).
   - Reports gain no timestamp, absolute path or unordered output, and the snapshot tests pass on all three systems (invariant 3).
   - Every finding names its rule id and check, quotes evidence from the input and gives a fix, and text from a server or a config is escaped wherever it is written (invariant 4).
   - No released rule id, CLI flag, exit code or file format changes meaning, and a changed snapshot of any of them is explained in the pull request (invariant 5).
   - No secret value reaches the model, and the marker-secret test still passes (invariant 6).
   - No scan creates or changes `lintmark.lock` (invariant 7).
   - A new or changed check has fixtures that must fire and near misses that must not, its findings on the corpus are labelled, and it is in the default set only if it meets the target (invariant 8).

---

## 6. Versioning & Releases

`Lintmark` follows [Semantic Versioning 2.0.0](https://semver.org/):

- `v0.1.0` – `v0.N.0`: Vertical pre-GA phases leading to feature completion, as planned in `docs/ROADMAP.md`.
- `v1.0.0-rc.1`: Feature-complete release candidate for final testing and sign-off.
- `v1.0.0`: General Availability release with the backwards-compatibility guarantees below.

From `v1.0.0`, within each major version:

- **Rule ids:** a released rule id keeps its meaning and its documentation address, and is never reused for a different check.
- **Command line:** the flags keep their names and meaning.
- **Exit codes:** each exit code keeps its meaning, and the incomplete code still outranks the findings code.
- **File formats:** every release reads a `lintmark.lock` and a suppression file written by any earlier release of the same major version, and the fields of the JSON report keep their names and meaning. A new field may be added.

A new check, or a check that moves from the audit set to the default set, can add findings to an existing scan. That is not a breaking change, but it happens only in a minor or major release and the change log lists it.

A change that breaks any of these waits for the next major version and is marked with `!` in its pull request title.

A release starts from `main` once a pull request has set the new version in `Cargo.toml` and added its section to `CHANGELOG.md`. The owner pushes the tag `v<version>` to that commit, and the `Release` workflow, which `cargo-dist` generates from `dist-workspace.toml`, builds and attests the binaries, publishes them to GitHub Releases with the change log section as the release notes, and publishes the crate to crates.io.
