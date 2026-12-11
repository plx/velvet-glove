# Review instructions: `crates/hookkit-pkl-config`

This crate owns the Pkl policy schema (`src/builtins/Config.pkl` and its Rust
mirror `src/schema.rs`), policy discovery and merging, Pkl evaluation,
catalog validation, and the builtin tool specs in `src/builtins/tools/`.
Rules for the fixture cases that go with a spec are in
`crates/velvet-glove/REVIEW.md`.

## Schema, discovery, and evaluation

- **The schema is a public contract.** Users' committed policies amend
  `Config.pkl`. A new field must be optional with a documented default.
  Removing, renaming, or retyping a field, or tightening one (narrowing a
  union, adding a constraint), breaks existing policies: report it as
  Important unless the change provides a compatible path. `Config.pkl`,
  `schema.rs`, and `docs/configuration.md` must agree on names, types, and
  defaults.
- **Builtin keys are public.** `Builtins.<name>` is derived from the file
  name `tools/<name>.pkl` (`cargo_fmt.pkl` becomes `cargoFmt`), so renaming a
  spec file renames the key users reference. `Builtins.pkl` is a placeholder
  that is regenerated at runtime; edits to it have no effect.
- **Only Pkl sources under `src/builtins/`.** `src/eval.rs` embeds that whole
  tree in the binary and writes every file in it to a staging directory on
  each policy evaluation, which means on every hook run.
- **Patch semantics.** Settings merge field by field with presence
  preserved: an absent field inherits, `settings.exclude` appends unless
  `merge.resetExclude` is set, `run` is replaced only when the incoming list
  is non-empty, and resets apply in the order documented in `src/merge.rs`.
  A new setting must go through the patch type with presence preserved.
  Defaulting it at patch time silently resets earlier layers.
- **Discovery order.** The home policy comes first, then every
  `.velvet-glove/post-tool-use.pkl` from the filesystem root down to the
  workspace, then the `.local.pkl` files in the same order, with later files
  winning. Legacy `.agent-hook-kit` files are read at lower precedence. Any
  precedence change is user-visible and needs docs.
- **Evaluation staging.** Staging directories are created exclusively and
  owner-only. A directory someone pre-created in a shared temp dir must be
  rejected, not reused. Evaluation errors are re-attributed from the staged
  copy to the user's file, including its canonical spelling.
- **Catalog validation strictness.** `Strictness::Builtin` must stay at least
  as strict as `Strictness::User`. Report any relaxation of the builtin
  rules: every mutating command declares `writes`, every check is
  `writes = "none"`, a builtin without `workflows` has a read-only final
  phase, and `WorkspaceIndicator` is not used with
  `workspaceFallback = "project-root"`.
- **Pkl floor.** Using a Pkl feature newer than 0.31.1 means raising the
  floor everywhere the root `REVIEW.md` lists.

## Builtin tool specs (`src/builtins/tools/`)

Each spec describes how to invoke a formatter or linter the user already has
installed. Read `docs/validation-architecture.md` first: its anti-goals and
archetypes are the bar for every change here.

### What Important means here

- **Validation work that changes runtime behavior without a demonstrating
  fixture.** Validation work may change a spec's runtime fields (argv, exit
  codes, scope, `writes`, file selection, workspace settings) only to fix a
  behavior that a fixture case under
  `crates/velvet-glove/tests/tool-fixtures/<tool-id>/` demonstrates. The
  fixture proves the bug; the diff fixes it; nothing else moves. Comments
  and `detect` metadata are exempt. Other runtime changes need probe
  evidence (tool and version) or a fixture, per the root `REVIEW.md`.
- **Embedded logic.** An embedded program, a version or hash check, a new
  `program` override, or an `sh -c` shim beyond a reviewed one-liner such as
  yq's diff pipeline.
- **Exit codes that misclassify.** The tool has a flag or a distinct exit
  code that separates findings from operational failures, and the spec does
  not use it (`gitleaks.pkl` and `betterleaks.pkl` pass `--exit-code 2` for
  this). Or a code the tool uses only for findings is classified `failure`.
  When the tool cannot separate them (cargo exits 101 for every error),
  mapping the shared code to `issues` is accepted, provided the header
  documents the collision. If some operational failure still exits with a
  distinct code (rustup's exit 1 for cargo, a usage error exiting 2), the
  `operational-failure` fixture exercises that code; skip it, with a note,
  only when no operational failure can be told apart from a finding.
- **Writes that go unreported.** A check (`check`, or a `verify` phase) that
  rewrites source or project files or leaves files beside them, or a remedy
  whose `writes` scope is narrower than what the tool actually writes. A
  tool's own cache (`.mypy_cache/`, `.ruff_cache/`, cargo's `target/`) does
  not count.
- **Scope leaks.** A flag (`--workspace`, `--all`, a directory argument) that
  widens a tool past the job's files or owning package when the tool can be
  scoped to them (`cargo_clippy.pkl`'s `--no-deps` and `gitleaks.pkl`'s
  per-file invocation are the precedents). Also a wider scope the spec does
  not declare through `checkScope`, `invocation`, and a matching `writes`.
  Declared widening that the tool needs to reach the edited files, such as
  `tf_lint.pkl`'s `--recursive`, is accepted.
- **Disruptive tools that `init` would enable.** A tool whose remedy deletes
  code or changes semantics rather than formatting (removing unused bindings
  or exports, renaming identifiers, applying unsafe fixes), or that is slow
  or disruptive (running a test suite), must never be selected by default.
  Either keep it opt-in only (no `indicators`, no `contains`, no
  `default = true`, as `deadnix.pkl` and `mix_test.pkl` do), or make it
  config-only (`indicators` or `contains` that match only the tool's own
  configuration, as `knip.pkl`, `typos.pkl`, and `codespell.pkl` do). Either
  way, `note` gives the reason. Report a disruptive tool that sets
  `default = true`, or whose `indicators` or `contains` match projects that
  never configured it. The accepted exception is a role default whose safe
  autofix only removes unused imports, as Ruff's does (F401): `README.md`
  and `docs/configuration.md` give an `--ignore F401` recipe to opt out.
  Hooks never read `detect`; only `init` does.
- **Hidden syntax errors.** A flag that suppresses the located error the
  runner needs to classify a syntax error as a source issue (for example,
  `--quiet` on Ruff's format check before Ruff 0.16).

### Always check

- The spec matches one of the five archetypes (batch formatter, workspace
  linter with autofix, plain checker, per-file checker, stdout-diff
  formatter) in structure and scale.
- Flags come from the tool's stable documented interface across the release
  series users run, not only the newest release. A recently added flag needs
  a comment naming the minimum version.
- Output the runner reads is deterministic: no timestamps or timings that
  attribution or the loop guard would see. `--log-level error` on gitleaks is
  the precedent.
- `installHint` names the tool and its mainstream install command, and
  nothing more: no versions, no links to specific builds.
- The header comment records any limitation the tool cannot express, such
  as an exit-code collision or a parser that silently accepts garbage, and
  agrees with the argv and exit codes beneath it. The probed tool version
  must appear somewhere reviewable: the "Tested with" column of
  `docs/tool-support.md`, the commit or PR description, or the header.
- `workflows` (deferred) and `phases` (immediate) agree on flags, `extraArgs`
  placement, and exit-code meaning, so a user's override reaches both and the
  check agrees with the fix.
- A new or changed tool updates its row in `docs/tool-support.md` (and the
  spec count in its introduction when a spec is added or removed). If CI
  should cover it, it is added to the core or broad tier in
  `.github/real-tools/`.

### Do not report

- Spec length, multiline strings, long hex literals, argv token length, and
  the `program` allowlist: guardrail tests enforce them.
- Staleness of `docs/builtin-deferred-workflow-audit.md`: a test enforces it.
- Missing `--no-color` or similar flags: excerpts are ANSI-stripped.
- Suggestions to add `enabled = false` to a phase or workflow of a tool that
  `detect` already keeps opt-in. A second opt-in with no demonstrated bug is
  a spec change the anti-goals forbid.
