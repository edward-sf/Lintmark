# Contributing & DevOps Conventions

Welcome to `Lintmark`! This document establishes the repository workflow, branch naming, commit conventions, and branch protection standards used to take `Lintmark` cleanly to `v1.0.0` and beyond.

---

## 1. Branch Protection (`main`)

Where GitHub offers rulesets to this repository, the `main` branch is protected by an active GitHub Repository Ruleset (**Protect main**) and these settings; `SECURITY.md` lists any protection GitHub does not offer it:

- **Pull Requests required:** Direct pushes to `main` are blocked; every change lands via a PR.
- **Linear history enforced:** Merge commits are disabled; **Squash & Merge** is the default (using the PR title as the commit subject), with Rebase & Merge available when multi-commit history is intentional.
- **Force pushes & deletions blocked:** `main` cannot be force-pushed or deleted.
- **Required status checks:** `PR Conventions`, `Secret scan`, and the nine checks of the `CI` workflow: `Format`, `Lint`, `Test (Linux)`, `Test (macOS)`, `Test (Windows)`, `Build`, `Audit`, `Package` and `Release workflow`. CodeQL analyses the Rust code and the workflow files on every pull request and reports to the Security tab; it is not a required check.
- **Conversation resolution:** All PR review threads must be resolved prior to merge.
- **Auto-delete head branches:** Merged PR branches are deleted automatically on GitHub.

---

## 2. Branch Naming Convention

All feature and maintenance branches must follow:

```text
<type>/<issue-number>-<short-kebab-summary>
```

For small maintenance or documentation changes that have no sub-issue, and only for those, `<issue-number>-` is omitted:

```text
<type>/<short-kebab-summary>
```

A pull request from such a branch closes no issue.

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
| `security/` | Security fixes and hardening |
| `release/` | Release preparation branches |

> Automated dependency bots (`dependabot/*`, `renovate/*`) are automatically exempted by CI.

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
- **Linking PRs:** The pull request that completes a sub-issue uses `Closes #<number>` in its description, so merging it closes the sub-issue and updates its parent's progress; when a sub-issue needs a second pull request, the earlier one uses `Refs #<number>`.
- **Labels and milestone on PRs:** Every pull request carries the same `area:*` labels and the same milestone as the sub-issue it addresses. A pull request with no sub-issue takes the `area:*` label for what it changes and the milestone its work belongs to, which is `v1.0.0` until that release is out.

Each sub-issue is sized for one or two focused pull requests. Each sub-issue owns one branch, named `<type>/<issue-number>-<short-kebab-summary>`. No branch carries work for two issues. Each pull request addresses exactly one sub-issue. The pull request that completes it uses `Closes #<number>`; when a sub-issue needs a second pull request, the earlier one uses `Refs #<number>`.

---

## 5. Pull Request Checklist

Before requesting review or merging a PR, verify:

1. Branch name and PR title pass the `PR Conventions` check.
2. PR links its one sub-issue with `Closes #N`, or `Refs #N` if a later PR will complete it, and carries that sub-issue's `area:*` labels and milestone.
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
