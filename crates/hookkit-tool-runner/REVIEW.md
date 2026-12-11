# Review instructions: `crates/hookkit-tool-runner`

This crate is the runtime for both product paths: immediate PostToolUse
(`src/immediate/`) and deferred Stop (`src/deferred/`), plus the shared file
selection, job planning, process plumbing, classification, attribution,
excerpts, artifacts, and per-harness output lowering. `docs/architecture.md`
is its specification. A change that contradicts it without updating it is
Important.

## Classification and attribution

- A file is `auto-fixed` when a remedy changed its bytes and no final check
  still blames it. A check-less workflow (translated from a user tool whose
  phases only mutate) has no final check: its writes are reported
  `auto-fixed` with `unverified` set. In immediate mode, writes made before
  a later phase failed or timed out are reported in the auto-fix line next
  to the operational notice. At Stop, a remedy that wrote and then failed
  has its writes judged when its final check completes (auto-fixed if that
  check passes), next to the remedy's operational problem. Writes from a
  failed check-less remedy, or followed by a final check that failed
  operationally, currently reach only `summary.json`
  (`reports[].changed_files`): a known gap, not a guarantee. Report a change
  that drops writes even from the summary, or that marks a file auto-fixed
  while a final check still attributes issues to it.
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
- Every tool command (run through `command.rs`) has a wall-clock timeout,
  unless the policy sets `commandTimeoutSeconds` or a tool's
  `timeoutSeconds` to 0, which disables it. On expiry the whole process
  group is killed, and output collection stops at
  the deadline or a short grace period, so a lingering descendant cannot
  hold the hook. The `git` calls in `vcs.rs` run without a timeout today; a
  new helper call like them is a Nit unless it can wait on input or the
  network.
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
  ANSI-free, project-relative excerpt. It never inlines full tool output.
  The only paths it may carry are the note `excerpt::with_log_note` adds to
  a cut, empty, or omitted excerpt (`…truncated; full log: <path>`,
  `(no diagnostic output; full log: <path>)`,
  `(output omitted; full log: <path>)`), the run directory in the fallback
  block reason (`turn_completion.rs`), the `Details: <log>` that
  `failure_messages` in `turn_completion.rs` adds to a configuration or
  reporting failure that blocks under `blockOnOperationalErrors`, and the
  `log:` and `run.summary_path` references in the default operational and
  coverage templates. Report any other new log or diagnostics path in agent
  text.
- Operational diagnostics never reach protocol stdout. Policy load errors,
  template render failures, and unwritable diagnostics directories become
  user notices, not hook failures.
- Remaining issues never block in immediate mode. They reach the agent as
  context on Claude Code and Codex; Antigravity's PostToolUse has no agent
  channel. Only these block or fail the hook: a missing executable under
  `missingToolPolicy = "harness-block"` (a blocking result) or
  `"hard-failure"` (a hook failure), and, on Antigravity, any agent message
  under `loweringPolicy = "strict"` or a loss record that cannot be written
  under `"best-effort-with-warnings"` (both hook failures). Report any other
  path that blocks or fails the hook.

## Tests

- New classification, attribution, or lowering behavior needs a hermetic
  test, not a real tool: a fake executable for execution flow
  (`src/deferred/execution_tests.rs`,
  `crates/velvet-glove/tests/runner_integration.rs`), or a direct unit test
  for matcher or lowering logic (`src/deferred/attribution.rs`,
  `src/deferred/lowering.rs`, `src/immediate/lowering.rs`). Real-tool
  coverage belongs in the fixture lane under
  `crates/velvet-glove/tests/tool-fixtures/`.
- A moved or renamed module updates the layout description in
  `docs/architecture.md`.

## Do not report

Duplication between the per-harness lowering arms, or suggestions to merge
them behind a shared output envelope or trait. Explicit per-harness lowering
is a design decision recorded in `docs/architecture.md`.
