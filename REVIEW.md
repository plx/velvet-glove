# Review instructions

Velvet Glove is a hook binary. It runs the formatters and linters a user
already has installed on the files a coding agent edits, autofixes quietly,
and reports what is left: tersely to the agent, verbosely to the user. Its
hook output is a wire protocol that Claude Code, Codex, and Antigravity act
on. A stray byte on stdout or a wrong exit status can block an agent's tool
calls or keep a session from stopping, so review every hook-facing change as
a protocol change.

`AGENTS.md` holds this project's rules for agents. Reviews load `CLAUDE.md`,
and this repository has none, so read `AGENTS.md` yourself and treat a
violation of it as Important. Before judging a change to builtin tool specs
or tool fixtures, read `docs/validation-architecture.md`. Before judging a
runner change, read `docs/architecture.md`.

Subdirectory `REVIEW.md` files add rules for each crate (including the
builtin tool specs, in `crates/hookkit-pkl-config/REVIEW.md`), `plugins/`,
`.github/`, and `docs/`. Rules for `crates/velvet-glove/tests/` and
`crates/velvet-glove/fixtures/` live in `crates/velvet-glove/REVIEW.md`.

## What Important means here

Reserve Important for findings that would make the shipped binary, plugin,
or policy schema behave wrongly for a user, or that break a rule in
`AGENTS.md` or `docs/validation-architecture.md`:

- **Misclassification.** A file reported with the wrong outcome (`clean`,
  `auto-fixed`, `manual`, `operational`); an issue or tool failure that is
  dropped, deduplicated away, or sent to the wrong audience; or a change
  reported as `auto-fixed` that no final check confirmed. Two exceptions are
  designed: a user-defined tool whose phases only mutate has no check, so
  its changes are reported `auto-fixed` with `unverified` set; and in
  immediate mode, writes made before a later phase failed or timed out are
  reported in the auto-fix line next to the operational problem, so the
  agent re-reads them.
- **Protocol breakage on a hook path.** Writing to stdout or stderr outside
  the native output the harness defines for that event, changing an exit
  status, or letting a hook exit 2 (Claude Code and Codex read 2 as a
  blocking decision).
- **Scope leaks.** Running, rewriting, or blaming files the agent did not
  edit (a sibling crate, a whole workspace, Git-ignored files, files outside
  the project root), or blocking Stop on issues that exist only in
  untouched files.
- **Agent-context bloat.** Full tool output, unbounded excerpts, ANSI
  escapes, or absolute paths in agent-facing text (file lists and excerpts
  are project-relative). The designed log pointers are the exception: the
  note `excerpt::with_log_note` adds to a cut or empty excerpt
  (`…truncated; full log: <path>`), the run directory in a fallback block
  reason, the `Details: <log>` of a configuration or reporting failure that
  blocks under `blockOnOperationalErrors`, and the `log:` and `summary.json`
  references in the default operational and coverage block templates.
  Report a new log or diagnostics path anywhere else. Also report any new agent-facing text
  on an *allowed* Stop: it costs a model turn, and on Claude Code it
  continues the turn.
- **Blocking loops.** Stop blocking again on unchanged issues within one
  stop-hook chain (Claude Code and Codex set `stop_hook_active`; on
  Antigravity, the Stop right after a block), more than
  `maxConsecutiveBlocks` blocks in a row, or a block with an empty
  `reason`. Blocking again on the same issues in a later user turn is
  intended, because manual work stays pending.
- **Product anti-goals.** Bundling, wrapping, version- or hash-pinning, or
  verifying the user's tool binaries; a new runtime dependency (an
  interpreter, a checksum chain, a forked tool); a program embedded in a
  spec.
- **Guardrail changes or evasion.** See "Always check".
- **Breaking user policies.** Renaming, removing, retyping, or tightening
  anything a user's `.velvet-glove/post-tool-use.pkl` can reference:
  `Config.pkl` classes and fields, `Builtins.<name>` keys (derived from
  `tools/<name>.pkl` file names), and the variables that custom
  `deferredReporting` and `messages` templates read (the context built in
  `deferred/reporting.rs`, the serde field names of the file and report
  models, and the keys `render_template` builds in `immediate/messages.rs`).
  Changing discovery or merge precedence also counts. A changed default is a
  user-visible behavior change that needs docs (see "Docs move with
  behavior"). It is
  Important only when it makes existing policies behave wrongly, for
  example by silently disabling a tool or widening its scope.
- **Portability.** Code, scripts, or CI steps that break on macOS or Linux
  (both are supported and tested), or Rust that needs a newer toolchain
  than the workspace `rust-version` (1.85).
- **Hardening regressions.** Shell interpolation of file paths, a file
  argument a tool could parse as an option, temp files or directories
  created non-exclusively or readable by others, a tool command (run
  through `command.rs`) that loses its wall-clock timeout, or a timeout that
  does not kill the whole process group. The `pkl` and `git` helper calls
  (`eval.rs`, `vcs.rs`, and the setup commands) run without timeouts today.
  A new one is a Nit unless it can wait on input or the network.

Naming, refactoring suggestions, comment wording, and alternative designs
that would also work are Nit at most.

## Pre-existing bugs

Report a pre-existing bug only when the change touches the code involved or
makes the bug easier to hit. Do not survey unrelated files.

## Cap the nits

Report at most five Nits per review, and at most three on a change that only
touches docs or fixtures.

## Do not report

- Anything CI already enforces: `cargo fmt`, Clippy with `-D warnings`, the
  Rust 1.85 `cargo check`, `cargo doc` build failures (CI does not deny
  rustdoc warnings, so a broken intra-doc link is still worth a Nit),
  missing rustdoc in the two library crates (`deny(missing_docs)`), plugin
  manifest validation (`just validate-plugins`), the guardrail budget
  tests, and the freshness of
  `THIRD_PARTY_LICENSES.md` and `docs/builtin-deferred-workflow-audit.md`
  (both generated and diff-checked in CI).
- The contents of generated or recorded files: `THIRD_PARTY_LICENSES.md`,
  `docs/builtin-deferred-workflow-audit.md`, `Cargo.lock`,
  `.copier-answers.yml`, and
  `crates/velvet-glove/hookkit-template.manifest.yml`.
- Stale names, paths, or plans in `docs/history/`. It is an archive and keeps
  historical names on purpose.
- `unwrap`, `expect`, or `panic!` in tests and test-support code.
- Suggestions that contradict the anti-goals: pinning a tool harder, adding a
  version preflight, wrapping a tool in a script, provisioning a tool with a
  bespoke environment, or eliminating a skip that is already explained. An
  explained skip is an acceptable steady state.
- Suggestions to compare fixture stdout or stderr bytes, or message wording.
  Fixtures assert semantics only, on purpose.
- The HookKit Git `rev` pins in `Cargo.toml`. HookKit is not published, so
  pinning it to a commit is intentional. The "never pin" rule is about the
  user's tools, not this project's dependencies.

## Always check

- **Guarded paths.** These files need a human-applied `guardrail-change`
  label: `docs/validation-architecture.md`,
  `crates/hookkit-pkl-config/tests/guardrails.rs`,
  `crates/velvet-glove/tests/guardrails.rs`,
  `scripts/generate-tool-validation-issues.sh`, and
  `.github/workflows/guardrail-check.yml`. If the change touches one, say so
  at the top of the summary, and report any raised limit, weakened
  assertion, or new allowlist entry as Important.
- **Guardrail evasion.** Report as Important any change that fits under a
  guardrail by working around it rather than by staying small: splitting a
  spec across modules to fit the line budget, assembling a long string from
  fragments to dodge the multiline-string, hex, or argv-token checks,
  generating fixture content at test time instead of committing it under
  `crates/velvet-glove/tests/tool-fixtures/`, or relabeling work to avoid a
  guarded path.
- **Size.** Per-tool validation work should land in about 300 changed lines.
  If a per-tool change is far larger, say so in the summary and ask whether
  an issue was opened first, as `docs/validation-architecture.md` requires.
- **Evidence for tool behavior.** A claim about a third-party tool's exit
  codes, flags, or output should name the tool version it was probed with
  (in the PR description, commit message, or spec comment) or be
  demonstrated by a fixture. Hold your own findings to the same bar: cite
  `file:line` in this repository, or upstream documentation, rather than
  inferring a tool's behavior from its name.
- **Docs move with behavior.** A user-visible change (CLI flags, exit codes,
  defaults, messages, Pkl fields, environment variables, the Pkl version
  floor) updates every place that states it: `README.md`,
  `crates/velvet-glove/README.md`, `docs/configuration.md`,
  `docs/architecture.md`, `docs/tool-support.md`, the `Config.pkl` doc
  comments, and the shipped skill under
  `plugins/velvet-glove/skills/working-with-velvet-glove/`. Users' agents
  read that skill, so a stale instruction there is Important when following
  it would do the wrong thing.
- **Lockstep pins.** A HookKit bump changes every `rev` in `Cargo.toml` and
  every README line that quotes the commit. A Pkl floor change updates
  `scripts/release-check.sh`, the CI install step, `doctor`'s version check
  in `crates/velvet-glove/src/commands/project.rs`, the fixture harness in
  `crates/velvet-glove/tests/tool_fixtures.rs`, and the docs and skill text
  listed above.
- **Dependencies.** A new or bumped crate must build on Rust 1.85 (the
  `globset` pin in `Cargo.toml` is the precedent) and shows up in
  `Cargo.lock`. Only runtime dependencies of the shipped binary appear in
  `THIRD_PARTY_LICENSES.md`: `about.toml` excludes dev- and
  build-dependencies, and CI diff-checks the file.
- **Shell portability.** Scripts, the `justfile`, the plugin launcher, and
  workflow `run:` steps run on macOS and Linux. Report GNU-only usage
  (`grep -P`, `sed -i` without a suffix argument, `date -d`, `stat -c`,
  `find -printf`, `xargs -r`) and bashisms in files run with `sh`.
- **Committed artifacts and secrets.** Report newly added crash dumps, logs,
  build output, editor files, or anything `.gitignore` matches, and anything
  that looks like a real credential, including sample tokens with a real
  provider prefix (GitHub push protection rejects those).
