# 0007 Near-Match Detection

## Goal

Detect conservative near matches between proposed paths and canonical paths.

This spec adds near-match detection only. It does not implement policy
decisions.

## Files To Create Or Edit

- `crates/agentic-policy/src/path.rs`

## Inherited Requirements

This spec inherits all prior requirements unless explicitly superseded. Keep
existing public APIs, canonical types, CLI behavior, path extraction, path
normalization, and intent classification behavior from prior specs.

Do not delete and recreate existing manifest or source files to perform this
change. Edit them in place.

Do not remove or replace tests from prior specs. This spec adds near-match
coverage on top of extraction, normalization, and intent coverage.

## Required Function

Create:

```rust
pub fn is_near_match_path(proposed_relative: &str, canonical_relative: &str) -> bool
```

## Required Behavior

The v0 algorithm is conservative:

1. Normalize path separators to `/`.
2. Split each path into parent directory and file name.
3. Require exact parent directory match.
4. Require file names to be different.
5. Return true when file name edit distance is `1` or `2`.
6. Return false otherwise.

This intentionally prefers false negatives over false positives.

## Examples

| proposed | canonical | result |
| --- | --- | --- |
| `orchestrator/src/context_leder.rs` | `orchestrator/src/context_ledger.rs` | true |
| `orchestrator/src/context_ledler.rs` | `orchestrator/src/context_ledger.rs` | true |
| `orchestrator/src/context_ledger.rs` | `orchestrator/src/context_ledger.rs` | false |
| `orchestrator/src/README.md` | `orchestrator/src/context_ledger.rs` | false |
| `tests/context_leder.rs` | `orchestrator/src/context_ledger.rs` | false |

## Implementation Notes

Implement a small local Levenshtein edit distance function. Do not add a crate
for edit distance in this spec.

The function only needs to handle UTF-8 safely enough for Rust strings. It may
compare by `char`.

## Non-Goals

- Do not compare full paths when parent directories differ.
- Do not scan the filesystem for alternatives.
- Do not implement fuzzy directory matching.
- Do not implement policy evaluation.

## Acceptance Tests

- `cargo test -p agentic-policy near_match` passes.
- The `near_match` filtered test run must execute at least one test. If the
  output says `running 0 tests`, this spec is not complete.
- `cargo test -p agentic-policy path` still passes and runs tests.
- `cargo test -p agentic-policy normalize` still passes and runs tests.
- `cargo test -p agentic-policy intent` still passes and runs tests.
- `cargo test --workspace` passes.

## Manual Verification Command

```bash
cargo test -p agentic-policy near_match
cargo test -p agentic-policy path
cargo test -p agentic-policy normalize
cargo test -p agentic-policy intent
cargo test --workspace
```
