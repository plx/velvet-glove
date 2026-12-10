# Review instructions: `.github`

CI for the workspace: the hermetic lane (`workflows/velvet-glove-hook-ci.yml`),
the guardrail label check (`workflows/guardrail-check.yml`, itself a guarded
path), and the real-tool fixture lane (`workflows/real-tool-fixtures.yml`,
with its tool tiers in `real-tools/mise.toml` and
`real-tools/broad/mise.toml`).

## What Important means here

- **A weaker hermetic lane.** It drops `ubuntu-latest` or `macos-latest`,
  stops checking the declared MSRV, or starts installing real formatters or
  linters (those belong to the real-tool lane).
- **Pinning or bespoke provisioning in the real-tool lane.** Exact patch
  pins, hashes, or version preflights for tools under test, or custom
  builds, containers, or self-hosted or host-specific runners. Tools float
  within a major/minor prefix or `latest`. Pkl is the one fixed version,
  because it is the runtime's floor.
- **A wrong required set.** A tool made required
  (`VELVET_GLOVE_FIXTURE_REQUIRED_TOOLS`) that is not in the core tier, or a
  broad-tier install that can fail the job.
- **An unjustified exclusion.** A tool excluded from selection for any reason
  other than an environmental one that keeps it from passing on hosted
  runners, or excluded without both a comment in the workflow and a matching
  note in `crates/velvet-glove/tests/tool-fixtures/README.md`.
- **Workflow security.** Broader token `permissions`, a
  `pull_request_target` trigger, or untrusted pull request text (title,
  body, branch name) interpolated directly into a `run:` script.

## Always check

- The real-tool lane's `paths:` filter still covers the specs, fixtures,
  harness, run script, and tier configs after any file moves.
- Platform skips are documented both as a comment in the relevant
  `mise.toml` and in the fixtures README's platform-skip list.
- The MSRV job's toolchain matches `rust-version` in `Cargo.toml`, and the
  Pkl version CI installs matches the floor in `scripts/release-check.sh`.
- `run:` steps work on both macOS and Linux runners, or are guarded by OS.
