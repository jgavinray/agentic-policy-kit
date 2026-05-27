# 0004 Tool Path Extraction

## Goal

Extract a target path from canonical `ToolEvent.tool_input`.

This spec adds deterministic path extraction only. It does not normalize paths
or evaluate policy.

## Files To Create Or Edit

- `crates/agentic-policy/src/lib.rs`
- `crates/agentic-policy/src/path.rs`

## Inherited Requirements

This spec inherits all prior requirements unless explicitly superseded. Keep
existing public APIs, canonical types, and CLI behavior from prior specs.

Do not delete and recreate existing manifest or source files to perform this
change. Edit them in place.

Do not remove existing tests from prior specs.

## Required Function

Create:

```rust
pub fn extract_target_path(event: &ToolEvent) -> Result<String, DecisionReason>
```

The function checks `event.tool_input` for these string fields, in order:

1. `file_path`
2. `path`
3. `filename`

Return the first non-empty string value after trimming leading and trailing
ASCII whitespace.

If no path is found, return:

```rust
Err(DecisionReason::MissingPathField)
```

If a field exists but is not a string, continue checking the remaining fields.

## Examples

```json
{"file_path":"src/lib.rs"}
```

Returns `src/lib.rs`.

```json
{"path":"README.md"}
```

Returns `README.md`.

```json
{"filename":"Cargo.toml"}
```

Returns `Cargo.toml`.

```json
{"command":"cargo test"}
```

Returns `MissingPathField`.

## Tests

Add table-driven tests for:

- `file_path`
- `path`
- `filename`
- precedence when multiple fields exist
- empty string
- non-string value
- missing path field

## Non-Goals

- Do not inspect tool names.
- Do not normalize paths.
- Do not touch the filesystem.
- Do not classify tool intent.
- Do not change CLI behavior except through existing tests.

## Acceptance Tests

- `cargo test -p agentic-policy path` passes.
- The `path` filtered test run must execute at least one test. If the output
  says `running 0 tests`, this spec is not complete.
- `cargo test --workspace` passes.

## Manual Verification Command

```bash
cargo test -p agentic-policy path
cargo test --workspace
```
