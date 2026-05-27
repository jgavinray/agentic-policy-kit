# 0008 Path Drift Policy

## Goal

Implement the first real policy: deny path drift before filesystem mutation.

This spec combines canonical types, path extraction, path normalization, intent
classification, and near-match detection.

## Files To Create Or Edit

- `crates/agentic-policy/src/lib.rs`
- `crates/agentic-policy/src/policy.rs`
- existing helper modules as needed

## Inherited Requirements

This spec inherits all prior requirements unless explicitly superseded. Keep
existing public APIs, canonical types, CLI behavior, path extraction, path
normalization, intent classification, and near-match behavior from prior specs.

Do not delete and recreate existing manifest or source files to perform this
change. Edit them in place.

Do not remove or replace tests from prior specs. This spec turns the placeholder
evaluator from `0003` into the real path drift evaluator, but all helper
modules and their tests remain required.

## Required Behavior

`evaluate(contract, event)` must:

1. Validate that `contract.schema_version == 1`.
2. Extract the target path from the tool event.
3. Normalize the target path relative to `event.cwd`.
4. Classify tool intent.
5. Compare the normalized target path against `contract.canonical_paths`.
6. Return `deny/path_drift_near_match` when:
   - the intent is `CreateNewFile` or `UpdateExistingFile`
   - the target relative path is not an exact canonical path
   - the target relative path is a near match for a canonical path
   - `UpdateExistingFile` is present in `allowed_mutations`
7. Return `allow/allowed_by_contract` when:
   - the target relative path exactly matches a canonical path
   - the intent is included in `allowed_mutations`
8. Return `deny/new_file_not_allowed` when:
   - the intent is `CreateNewFile`
   - `CreateNewFile` is not present in `allowed_mutations`
   - no more specific path-drift denial applies
9. Return `deny/mutation_not_allowed` when:
   - the intent is a known file mutation
   - the mutation is not included in `allowed_mutations`
10. Return `deny/missing_path_field` when no target path is present.
11. Return `deny/unsupported_tool_event` for unsupported tool events.

## Required Denial Message

For `path_drift_near_match`, use:

```text
Attempted to create or edit a near-miss path for an existing requested file.
```

## Required Recovery Actions

For `path_drift_near_match`, return:

```json
["read_canonical_path", "stop_and_report"]
```

For other deny decisions, return an empty list unless already defined by the
contract.

## Non-Goals

- Do not implement `challenge`.
- Do not implement `terminate`.
- Do not track repeated invalid recovery.
- Do not add host adapters.
- Do not parse shell commands.
- Do not parse patch text.

## Acceptance Tests

Add integration-style unit tests for:

- allow exact canonical `Write` to existing file
- deny `Write` to `context_leder.rs` near match
- deny new unrelated file when create is not allowed
- deny missing path field
- deny unsupported tool
- The policy tests must execute at least one test. If a filtered or workspace
  test output says `running 0 tests` for the policy coverage, this spec is not
  complete.
- `cargo test -p agentic-policy path` still passes and runs tests.
- `cargo test -p agentic-policy normalize` still passes and runs tests.
- `cargo test -p agentic-policy intent` still passes and runs tests.
- `cargo test -p agentic-policy near_match` still passes and runs tests.

## Manual Verification Command

```bash
cargo test -p agentic-policy policy
cargo test -p agentic-policy path
cargo test -p agentic-policy normalize
cargo test -p agentic-policy intent
cargo test -p agentic-policy near_match
cargo test --workspace
```
