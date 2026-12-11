# Review instructions: `crates/velvet-glove`

The executable: CLI parsing and dispatch (`src/scaffold/`), the setup
commands (`src/commands/`), and the hook entry points. This file also covers
`tests/` (including `tests/tool-fixtures/`) and `fixtures/`, because Code
Review skips `REVIEW.md` files inside directories named `tests` or
`fixtures`.

## CLI and hooks

- **Protocol output.** For the hook commands (`post-tool`,
  `post-tool-immediate`, `turn-completion`, `session-start-state`), stdout,
  stderr, and the exit status are protocol output. Report any `println!`,
  `print!`, or unconditional `eprintln!` reachable from a hook path as
  Important.
- **Exit statuses.** A hook command's argument error exits 1, never Clap's
  2, because Claude Code and Codex read 2 as a blocking decision. Setup
  commands keep Clap's 2. `check` exits 0 (clean or auto-fixed), 1 (manual
  fixes needed), or 2 (a tool could not run, or the policy is broken); report
  any change that lets one meaning leak into another. `HOOK_COMMANDS` in
  `src/scaffold/cli.rs` must list every hook subcommand.
- **Explicit invocation.** Hook commands require `--harness` and never guess
  the event or the harness from the input JSON. An option a command would
  ignore is rejected, not silently accepted.
- **Setup commands share the runner's resolver.** `init`, `doctor`, and
  `tools` search for project-local executables from the directories of the
  tool's own matching files up to the project root, through the runner's
  `local_program`, as `docs/configuration.md` describes. They give one answer
  per tool by design, so a hit in one workspace does not prove every
  workspace's jobs resolve; do not report that limitation unless a change
  makes it worse. Report a change that searches only the project root, adds
  a second resolver that can drift from the runner's, or resolves program
  paths against the process's working directory.
- **`init` is conservative.** It never overwrites a policy without
  `--force`, leaves `.local.pkl` files alone, and enables a builtin only when
  the project has matching files, its executable resolves, and either the
  project's config points at it or it is its role's default. Opt-in-only
  tools are never enabled, and config-only tools only when their own
  configuration is present (see `crates/hookkit-pkl-config/REVIEW.md`).
- `unsafe_code` is forbidden in this crate.

## Do not report (CLI)

`src/scaffold/` started from a HookKit Copier template and has diverged on
purpose. Do not suggest re-applying or re-syncing the template.

## Tests and native event fixtures

- `fixtures/<harness>/*.json` mirror each harness's real wire format. A
  change should say which harness version it reflects. Report fields that no
  harness sends.
- `tests/guardrails.rs` is a guarded path (see the root `REVIEW.md`).

## Tool fixtures

Cases live in `tests/tool-fixtures/<tool-id>/<case>/`, and
`tests/tool-fixtures/README.md` defines their format.

Important here:

- **A wrong outcome.** `case.json`'s `outcome` must describe what the case
  really exercises. An `operational-failure` case must be something the
  agent cannot fix by editing its file: a bad tool config, a crash, or a
  usage error. A syntax error in the edited file is `manual`, in a
  `syntax-error` case. A case named for an issue that actually fails
  operationally (a SQL linter with no dialect configured, say) is
  mislabeled.
- **Weakened expectations.** Changing a case's `outcome`, `files` map, or
  `expected/` post-state to make a failing case pass, or so that it accepts
  less, needs an explanation: the upstream change and the tool version that
  showed it, the runner or spec fix in the same PR that the new expectation
  reflects, or the mislabel being corrected. If the case fails because the
  spec is wrong, the spec is what should change.
- **A skipped lane without a reason.** `"immediate": false` or
  `"deferred": false` requires a `note` that explains the limitation.

Always check:

- Fixtures assert semantics, never bytes: no stdout or stderr transcripts,
  and no legacy goldens (`claude.json`, `codex.stderr.txt`, `*.exit`).
- Inputs behave the same across the tool's tested release series. Prefer an
  input that old and new releases classify alike, such as an LF-majority
  input for `mixed-line-ending` or a lint rule that every supported release
  still autofixes, and say which versions were checked.
- Cases run deterministically, and offline unless the tool inherently needs
  the network (advisory-database scanners, `go mod tidy`). Such a tool stays
  out of `VELVET_GLOVE_FIXTURE_REQUIRED_TOOLS`, as gomod-tidy does, and the
  change says so. Otherwise prefer an offline input, as pinact's unpinnable
  branch reference does. Report a case that depends on timing.
- No real or real-looking secrets. Use generic sample keys, and avoid
  provider-prefixed tokens such as `ghp_` or `AKIA`.
- `expected/` files captured with `VELVET_GLOVE_FIXTURE_CAPTURE_EXPECTED=1`
  are reviewed as the output a correct tool should produce, not accepted
  because the tool produced them.
- A new fixture tool is added to the real-tool lane's core or broad tier in
  `.github/real-tools/`, or the change says why not.

Do not report fixture size, file counts, case counts, or symlinks: guardrail
tests enforce them.
