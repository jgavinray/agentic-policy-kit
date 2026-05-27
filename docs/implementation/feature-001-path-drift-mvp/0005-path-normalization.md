# 0005 Path Normalization

## Goal

Normalize event target paths relative to the event `cwd`.

This spec adds path normalization only. It does not implement near-match
detection or policy evaluation.

## Files To Create Or Edit

- `crates/agentic-policy/src/path.rs`

## Inherited Requirements

This spec inherits all prior requirements unless explicitly superseded. Keep
existing public APIs, canonical types, CLI behavior, and path extraction
behavior from prior specs.

Do not delete and recreate existing manifest or source files to perform this
change. Edit them in place.

Do not remove or replace the path extraction tests from `0004`. This spec adds
normalization coverage on top of extraction coverage.

## Required Types

Create:

```rust
pub struct NormalizedPath {
    pub absolute: std::path::PathBuf,
    pub relative: String,
}
```

## Required Function

Create:

```rust
pub fn normalize_target_path(cwd: &str, raw_path: &str) -> Result<NormalizedPath, DecisionReason>
```

## Required Behavior

The function must:

1. Treat `cwd` as the workspace root.
2. Accept relative paths such as `src/lib.rs`.
3. Accept absolute paths only if they are under `cwd`.
4. Normalize `.` segments.
5. Reject paths that escape `cwd` through `..`.
6. Preserve missing final path components. Missing files cannot be
   canonicalized with `std::fs::canonicalize`, because path drift often targets
   files that do not exist yet.
7. Return `DecisionReason::UnsupportedToolEvent` for paths outside `cwd`.

## Path Rules

Use purely lexical normalization for the final target path. Do not require the
target file to exist.

Examples:

| cwd | raw path | result |
| --- | --- | --- |
| `/repo` | `src/lib.rs` | `src/lib.rs` |
| `/repo` | `/repo/src/lib.rs` | `src/lib.rs` |
| `/repo` | `./src/lib.rs` | `src/lib.rs` |
| `/repo` | `src/../README.md` | `README.md` |
| `/repo` | `../outside.rs` | error |
| `/repo` | `/tmp/outside.rs` | error |

## Tests

Add table-driven tests for all examples above.

Use temporary directories only if needed. Do not require the target file to
exist.

## Non-Goals

- Do not resolve symlinks.
- Do not implement Unicode normalization.
- Do not implement case folding.
- Do not detect near matches.
- Do not evaluate policy.

## Acceptance Tests

- `cargo test -p agentic-policy normalize` passes.
- The `normalize` filtered test run must execute at least one test. If the
  output says `running 0 tests`, this spec is not complete.
- `cargo test -p agentic-policy path` still passes and still runs extraction
  tests from `0004`.
- `cargo test --workspace` passes.

## Manual Verification Command

```bash
cargo test -p agentic-policy normalize
cargo test -p agentic-policy path
cargo test --workspace
```
