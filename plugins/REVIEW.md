# Review instructions: `plugins`

`plugins/velvet-glove/` is the plugin bundle that Claude Code and Codex users
install: the hook launcher (`scripts/run-velvet-glove.sh`), hook registration
(`hooks/hooks.json`), the two plugin manifests, and the
`working-with-velvet-glove` skill. Paths below are relative to that bundle.
The marketplaces that point to it are `.claude-plugin/marketplace.json` and
`.agents/plugins/marketplace.json` at the repository root. Everything in the
bundle is copied to users' machines, so report files added there that users
do not need.

## What Important means here

- **A loud or blocking launcher when the binary is missing.** It must stay
  quiet: `post-tool` prints nothing, `turn-completion` prints `{}` and exits
  0, and only `session-start-state` prints a one-line hint to stderr.
- **Unsafe exit statuses or stdout.** The launcher exiting 2 on any path, or
  writing anything but valid protocol output to stdout.
- **Wrong harness detection.** Codex sets both `PLUGIN_ROOT` and
  `PLUGIN_DATA`, Claude Code sets neither, and `VELVET_GLOVE_HARNESS`
  overrides both. In immediate mode, SessionStart and Stop are no-ops.
- **Skill text that misleads an agent.** A stale Pkl floor, a removed command
  or flag, a wrong exit-code meaning, or advice to change configuration
  beyond what the user asked for.

## Always check

- The launcher runs under `/bin/sh` on macOS and on Linux (dash). Report
  bashisms such as `[[ ]]`, arrays, `$'…'`, and `==` inside `[ ]`.
- A launcher behavior change updates the assertions in the
  `test-plugin-launcher` recipe in the root `justfile`.
- The Stop timeout in `hooks/hooks.json` leaves room for the slowest tools
  (each command may run for `settings.commandTimeoutSeconds`, 120 by
  default). A shorter timeout lets the harness kill the hook mid-run.
- The two manifests (`.claude-plugin/plugin.json` and
  `.codex-plugin/plugin.json`) agree on name, version, license, and
  description.
- The skill's reference files
  (`skills/working-with-velvet-glove/reference/*.md`) agree with `README.md`
  and `docs/configuration.md`. `SKILL.md` stays an overview that routes to
  the matching reference file.

## Do not report

Manifest schema problems: `just validate-plugins` checks them in CI.
