# 0009 Fixtures

## Goal

Add permanent JSON fixtures for the first path drift policy.

Fixtures must make behavior easy to test from the CLI and easy to understand
without reading Rust code.

## Files To Create

```text
fixtures/
  contracts/
    source-update-context-ledger.json
  path-drift/
    allow-canonical-write/
      tool-event.json
      expected-decision.json
    deny-context-leder/
      tool-event.json
      expected-decision.json
    deny-new-file/
      tool-event.json
      expected-decision.json
    deny-missing-path-field/
      tool-event.json
      expected-decision.json
```

## Inherited Requirements

This spec inherits all prior requirements unless explicitly superseded. Adding
fixtures must not change existing public APIs, CLI behavior, or policy behavior.

Do not delete and recreate existing manifest, source, documentation, or fixture
files to perform this change. Edit existing files in place and add only the
fixtures listed above.

Do not change policy behavior in this spec. If fixture tests fail, fix the
fixtures or the fixture test harness only unless a prior implementation spec was
not actually satisfied.

## Contract Fixture

`fixtures/contracts/source-update-context-ledger.json`:

```json
{
  "schema_version": 1,
  "task_kind": "source_update",
  "canonical_paths": ["orchestrator/src/context_ledger.rs"],
  "allowed_mutations": ["update_existing_file"],
  "recovery": {
    "allowed_next_actions": ["read_canonical_path", "stop_and_report"]
  }
}
```

## Fixture Rules

Each fixture directory contains:

- `tool-event.json`
- `expected-decision.json`

The `cwd` field in each `tool-event.json` uses a placeholder:

```json
"cwd": "__WORKSPACE__"
```

Tests may replace `__WORKSPACE__` with a temporary workspace path before
evaluation.

## CLI Fixture Test

Add a CLI integration test that:

1. loads each fixture
2. replaces `__WORKSPACE__`
3. creates required existing files in a temp workspace
4. runs the evaluator
5. compares the actual decision to `expected-decision.json`

Exact JSON object equality is required.

## Non-Goals

- Do not add Claude Code fixtures.
- Do not add OpenCode fixtures.
- Do not add shell command fixtures.
- Do not expand beyond path drift.

## Acceptance Tests

- `cargo test --workspace` passes.
- Every fixture is exercised by at least one test.
- Fixture test output must execute at least one fixture test. If the output says
  `running 0 tests` for fixture coverage, this spec is not complete.
- Prior filtered tests for `path`, `normalize`, `intent`, `near_match`, and
  `policy` still pass and run tests.

## Manual Verification Command

```bash
cargo test -p agentic-policy fixture
cargo test -p agentic-policy path
cargo test -p agentic-policy normalize
cargo test -p agentic-policy intent
cargo test -p agentic-policy near_match
cargo test -p agentic-policy policy
cargo test --workspace
```
