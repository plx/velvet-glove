# Review instructions: `crates/hookkit-tool-runner`

This crate is the runtime for both product paths: immediate PostToolUse
(`src/immediate/`) and deferred Stop (`src/deferred/`), plus the shared file
selection, job planning, process plumbing, classification, attribution,
excerpts, artifacts, and per-harness output lowering. `docs/architecture.md`
is its specification. A change that contradicts it without updating it is
Important.

## Classification and attribution

- A file is `auto-fixed` only when a remedy changed its bytes **and** its
  final check passed. Writes from a remedy or phase that later failed or
  timed out are not auto-fixes.
- A failing check that names a candidate at a source location
  (`path:line[:column]`) found a source issue in exactly those candidates.
  The exception is narrow on purpose. Report widening it (matching any
  mention of a path, non-candidate files, or output with no location), and
  report other new ways for output text to override a spec's declared
  exit-code classification.
- A failed remedy folds into the check's issues only when the final check
  blames this run's files. Otherwise it stays operational. Report any path
  that drops a remedy or tool failure without that justification.
- Deduplication may merge only structurally identical diagnostics. Text
  containment is not identity: `a.py:1: E1` is a substring of
  `a.py:1: E10`.
- Attribution must match every spelling of a candidate: absolute, workspace-
  and project-relative, paths with spaces, and canonical spellings
  (`/private/var` versus `/var` on macOS). Output that names only other
  existing files is out of scope and must not block. Output that names no
  file is attributed to every candidate.
- Immediate and deferred share `deferred/attribution.rs`, `excerpt.rs`, and
  the `deferredReporting.excerptMax*` budget. A semantic change to one path
  should land on the other too, or the PR should say why not.

## Scope

- Only candidate files reach tools. Git-ignored candidates (one
  `git check-ignore` per owning repository, so submodules answer for their
  own files) and candidates outside the policy's project root are dropped
  before any tool runs.
- Writes are discovered by snapshotting the declared `writes` scope, and
  glob- or workspace-wide remedies snapshot from the outermost workspace
  indicator. A write outside the snapshotted scope goes unreported, which is
  Important.
- Executables resolve per job through `settings.localBinDirs`, from each
  file's directory and the job's workspace up to the project root. Report a
  batch that runs one package's binary over files from another package.

## Processes

- There is no shell: argv tokens expand into an argv vector. Report any new
  `sh -c` or string-joined command line in the runner.
- Every subprocess has a wall-clock timeout. On expiry the whole process
  group is killed, and output collection stops at the deadline or a short
  grace period, so a lingering descendant cannot hold the hook.
- Workspace-relative file arguments that start with `-` render as `./-…`.
  Any new token or rendering path must keep that.
- Job parallelism is bounded (`jobs = 0` means available parallelism, capped
  at 8), and result ordering is deterministic whatever order jobs finish in.
- Tool runs on one project are serialized by the advisory project lock, and
  Stop attempts for one session by the runner-family lock. Report changes to
  lock scope or ordering that could let immediate, Stop, and `check` runs
  interleave on one project, or deadlock.

## Deferred state transaction

- The order is fixed: every command artifact durable, then `summary.json`
  committed, then pending state changed. A strict-lowering failure happens
  after the summary commit and before the pending-state change. A crash at
  any point must leave work pending, never silently discharged.
- Only manual, operationally incomplete, and unresolved work is requeued. A
  missing tool under the default `user-notice` policy is not retried.
  Observations written during execution stay pending independently.
- `summary.json` carries a `schema_version`. An incompatible shape change
  must bump it.
- The loop guard re-blocks only when a blamed file's bytes changed, bounded
  by `maxConsecutiveBlocks`. Antigravity has no `stop_hook_active`, so a
  Stop right after a block is presumed to continue the chain.

## Output lowering

- Lowering is explicit per harness. Check changes against the capability
  matrix in `docs/architecture.md`: an allowed Claude Code or Codex Stop has
  no agent channel (Claude Code's Stop `additionalContext` continues the
  turn), an Antigravity Stop can carry only `reason`, and the no-op output is
  `{}` for Claude Code and empty stdout for Codex.
- A blocked completion never has an empty `reason`.
- Agent text stays terse: the auto-fix line, file names, and a bounded,
  ANSI-free, project-relative excerpt. It never points the agent at a log or
  diagnostics path; those go to the user.
- Operational diagnostics never reach protocol stdout. Policy load errors,
  template render failures, and unwritable diagnostics directories become
  user notices, not hook failures.
- Immediate mode never blocks: remaining issues reach the agent as context.

## Tests

- New classification, attribution, or lowering behavior needs a hermetic
  test with a fake executable (`src/test_support.rs`,
  `src/deferred/execution_tests.rs`), not a real tool. Real-tool coverage
  belongs in the fixture lane under `crates/velvet-glove/tests/tool-fixtures/`.
- A moved or renamed module updates the layout description in
  `docs/architecture.md`.

## Do not report

Duplication between the per-harness lowering arms, or suggestions to merge
them behind a shared output envelope or trait. Explicit per-harness lowering
is a design decision recorded in `docs/architecture.md`.
