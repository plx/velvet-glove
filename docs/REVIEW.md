# Review instructions: `docs`

## What Important means here

The bar is narrower than for code. A finding in these docs is Important only
when the text states something false about current behavior that would lead
a user or an agent to misconfigure Velvet Glove, run the wrong command, or
misread a result: a wrong default, exit code, precedence order, field name,
command, or version floor. Other prose findings are Nit at most.

## Do not report

- Anything in `history/`. It is an archive that keeps old command names,
  crate paths, and plans on purpose.
- Anything in `builtin-deferred-workflow-audit.md`. It is generated from the
  builtin catalog, and a test fails when it is stale. A wrong row means the
  spec should change, not the doc.
- Wording, tone, or line-wrapping preferences.

## Always check

- `validation-architecture.md` is a guarded path. A change to it needs the
  `guardrail-change` label, and any loosened anti-goal, budget, or change
  policy is Important.
- Claims match the code they describe. Check settings and defaults against
  `crates/hookkit-pkl-config/src/builtins/Config.pkl` and
  `crates/hookkit-pkl-config/src/schema.rs` (including its `DEFAULT_*`
  constants), runner behavior against `crates/hookkit-tool-runner/`, CLI
  parsing and argument-error statuses against
  `crates/velvet-glove/src/scaffold/`, what `init`, `doctor`, `tools`, and
  `check` do (their exit codes and the Pkl version check) against
  `crates/velvet-glove/src/commands/`, and plugin environment variables
  against `plugins/velvet-glove/scripts/run-velvet-glove.sh`. Cite the line.
- The module map and the Stop lowering capability matrix in
  `architecture.md` match the code.
- In `tool-support.md`, the spec count in the introduction matches the files
  in `crates/hookkit-pkl-config/src/builtins/tools/`, and status icons follow
  the legend. "Validated" means probed against the real tool and passing the
  fixture lanes.
- Relative links resolve, and a fact stated in several places (`README.md`,
  `configuration.md`, the plugin skill's reference files) is updated in all
  of them.
