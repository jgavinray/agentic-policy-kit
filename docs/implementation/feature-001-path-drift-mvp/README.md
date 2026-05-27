# Feature 001: Path Drift Guardrail MVP

This feature set builds the first Agentic Policy Kit vertical slice:

```text
canonical pre-tool policy evaluation for path drift prevention
```

These micro-specs break the feature into small, ordered slices. They are written
for constrained coding agents: each spec has a narrow goal, explicit files,
strict non-goals, and acceptance checks.

The specs must be implemented in order. Do not skip ahead unless every prior
acceptance check passes.

## Scope

This feature set includes:

- Rust workspace setup
- canonical policy types
- canonical CLI evaluation
- path extraction
- path normalization
- tool intent classification
- near-match detection
- path drift policy evaluation
- path drift fixtures
- first Claude Code PreToolUse adapter

This feature set does not include:

- dependency-change policy
- schema-change policy
- readonly task policy
- shell command policy
- validation or completion-claim policy
- OpenCode adapter
- stateful repeated-recovery termination
- challenge/confirmation flows
- telemetry integration with `agentic-os`
- task contract generation from `agentic-os`

## Ground Rules

- Do not add behavior outside the current spec.
- Do not implement future policies early.
- Do not put host-specific adapter logic in `agentic-policy`.
- Do not call an LLM from the evaluator.
- Do not add network access to policy evaluation.
- Keep tests table-driven wherever practical.
- Preserve all prior spec requirements unless the current spec has an explicit
  `Supersedes` section.
- Do not delete and recreate existing source, manifest, documentation, or hook
  files as an edit strategy.
- If a hook blocks a write, satisfy the hook and retry the intended edit. Do
  not use shell deletion or file replacement as a workaround.
- Treat protected project files as edit-in-place targets, including
  `Cargo.toml`, `Cargo.lock`, README files, spec documents, and hook
  configuration files.
- Do not rewrite an existing source file wholesale when a small edit will do.
  Preserve existing tests, public functions, module declarations, and exports.
- Run the verification command listed in the current spec before moving on, and
  include prior acceptance checks that have not been explicitly superseded.

## Cumulative Implementation Contract

These specs are cumulative. A later spec may add behavior, but it must not
silently remove earlier public APIs, file structure, dependencies, tests, or
observable CLI behavior.

When a later spec intentionally replaces earlier behavior, it must say so in a
`Supersedes` section and name the exact prior requirement being replaced.

Examples:

- Spec `0002` adds canonical types. It must not remove the `crate_name()` public
  function from `0001`.
- Spec `0003` intentionally replaces the no-argument placeholder
  `agentic-guard` behavior with an `evaluate` command. That supersession is
  explicit in `0003`.
- Updating `Cargo.toml` means editing the manifest in place. Running `rm -f
  Cargo.toml` and recreating it is a destructive operation, not an edit.

## Constrained Agent Execution Loop

Use this loop for every spec. Do not improvise a broader workflow.

1. Read the current spec.
2. Read every file listed in `Files To Create Or Edit`.
3. List inherited requirements from prior specs before editing.
4. Make the smallest edit that satisfies the current spec.
5. Preserve all existing tests unless the current spec explicitly supersedes
   them.
6. Run the exact current-spec verification command.
7. Confirm the filtered test command actually ran tests. Output containing
   `running 0 tests` is a failed verification.
8. Run `cargo test --workspace`.
9. If any check fails, fix only the failing spec and rerun the same checks.
10. Stop after the current spec and report the result. Do not continue to the
    next spec unless explicitly instructed.

## Completion Report Format

After each spec, report:

```text
Spec: 000N
Files changed:
- path/to/file
Inherited requirements preserved:
- yes/no, with specific exception if superseded
Verification:
- command: ...
- result: passed/failed
- tests actually run: yes/no
Next spec:
- pending; do not start without instruction
```

If a filtered test command runs zero tests, mark the spec failed and add or
rename tests so the filter selects them.

## Sequence

1. [0001 Rust Workspace](0001-rust-workspace.md)
2. [0002 Canonical Types](0002-canonical-types.md)
3. [0003 CLI Evaluate JSON](0003-cli-evaluate-json.md)
4. [0004 Tool Path Extraction](0004-tool-path-extraction.md)
5. [0005 Path Normalization](0005-path-normalization.md)
6. [0006 Tool Intent Classification](0006-tool-intent-classification.md)
7. [0007 Near-Match Detection](0007-near-match-detection.md)
8. [0008 Path Drift Policy](0008-path-drift-policy.md)
9. [0009 Fixtures](0009-fixtures.md)
10. [0010 Claude Code Adapter](0010-claude-code-adapter.md)

## Completion Definition

The first iteration is complete when:

- `cargo test --workspace` passes
- `agentic-guard evaluate --contract ...` evaluates fixture events
- path drift from `context_ledger.rs` to `context_leder.rs` is denied
- a canonical path update is allowed
- a Claude Code PreToolUse denial adapter emits valid hook JSON
