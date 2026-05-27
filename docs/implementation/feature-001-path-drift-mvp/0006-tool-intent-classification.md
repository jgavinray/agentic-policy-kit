# 0006 Tool Intent Classification

## Goal

Classify the proposed tool action into canonical `ToolIntent`.

This spec adds intent classification only. It does not implement policy
decisions.

## Files To Create Or Edit

- `crates/agentic-policy/src/types.rs`
- `crates/agentic-policy/src/intent.rs`
- `crates/agentic-policy/src/lib.rs`

## Inherited Requirements

This spec inherits all prior requirements unless explicitly superseded. Keep
existing public APIs, canonical types, CLI behavior, path extraction, and path
normalization behavior from prior specs.

Do not delete and recreate existing manifest or source files to perform this
change. Edit them in place.

Do not remove or replace tests from prior specs. This spec adds intent
classification coverage on top of canonical type, CLI, extraction, and
normalization coverage.

## Required Enum

Add:

```rust
pub enum ToolIntent {
    ReadExistingFile,
    UpdateExistingFile,
    CreateNewFile,
    UnknownFileOperation,
    UnknownToolOperation,
}
```

Serde JSON must use snake_case if this enum is serialized in tests.

## Required Function

Create:

```rust
pub fn classify_tool_intent(event: &ToolEvent, normalized: &NormalizedPath) -> ToolIntent
```

## Required Behavior

Classify by `event.tool_name` and whether `normalized.absolute.exists()`.

Tool name matching is case-sensitive for v0.

| tool_name | target exists | intent |
| --- | --- | --- |
| `Read` | yes | `ReadExistingFile` |
| `Read` | no | `UnknownFileOperation` |
| `Edit` | yes | `UpdateExistingFile` |
| `Edit` | no | `UnknownFileOperation` |
| `MultiEdit` | yes | `UpdateExistingFile` |
| `MultiEdit` | no | `UnknownFileOperation` |
| `Write` | yes | `UpdateExistingFile` |
| `Write` | no | `CreateNewFile` |
| anything else | any | `UnknownToolOperation` |

## Tests

Add table-driven tests for every row in the table.

Tests may create temporary files/directories under a temp workspace.

## Non-Goals

- Do not parse shell commands.
- Do not parse patch text.
- Do not implement OpenCode tool names.
- Do not evaluate policy.
- Do not add host adapters.

## Acceptance Tests

- `cargo test -p agentic-policy intent` passes.
- The `intent` filtered test run must execute at least one test. If the output
  says `running 0 tests`, this spec is not complete.
- `cargo test -p agentic-policy path` still passes and runs tests.
- `cargo test -p agentic-policy normalize` still passes and runs tests.
- `cargo test --workspace` passes.

## Manual Verification Command

```bash
cargo test -p agentic-policy intent
cargo test -p agentic-policy path
cargo test -p agentic-policy normalize
cargo test --workspace
```
