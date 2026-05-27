# 0002 Canonical Types

## Goal

Define the canonical JSON-backed Rust types used by the evaluator.

This spec adds types only. It does not implement real policy decisions.

## Files To Create Or Edit

- `crates/agentic-policy/Cargo.toml`
- `crates/agentic-policy/src/lib.rs`
- `crates/agentic-policy/src/types.rs`

## Inherited Requirements

This spec inherits all requirements from `0001`:

- `crates/agentic-policy/src/lib.rs` must keep `crate_name()` public.
- The unit test for `crate_name()` must continue to pass.
- `agentic-guard` must still depend on `agentic-policy` by path.
- `cargo run -p agentic-guard` must still print `agentic-guard`.

Do not delete and recreate existing manifest or source files to perform this
change. Edit them in place.

## Dependencies

Add:

```toml
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

## Required Types

Define these public types in `types.rs` and re-export them from `lib.rs`.

```rust
pub struct TaskContract {
    pub schema_version: u32,
    pub task_kind: TaskKind,
    pub canonical_paths: Vec<String>,
    pub allowed_mutations: Vec<MutationClass>,
    pub recovery: RecoveryPolicy,
}
```

```rust
pub struct RecoveryPolicy {
    pub allowed_next_actions: Vec<AllowedNextAction>,
}
```

```rust
pub struct ToolEvent {
    pub phase: String,
    pub tool_name: String,
    pub tool_input: serde_json::Value,
    pub cwd: String,
}
```

```rust
pub struct PolicyDecision {
    pub decision: Decision,
    pub reason: DecisionReason,
    pub message: String,
    pub allowed_next_actions: Vec<AllowedNextAction>,
}
```

Enums:

```rust
pub enum TaskKind {
    ReadonlyCalibration,
    RecoveryOnly,
    ScopedImplementation,
    SourceUpdate,
    SkillUpdate,
    DependencyChange,
    SchemaChange,
}
```

```rust
pub enum MutationClass {
    ReadExistingFile,
    UpdateExistingFile,
    CreateNewFile,
    RunCommand,
    ValidationRun,
    CompletionClaim,
}
```

```rust
pub enum AllowedNextAction {
    ReadCanonicalPath,
    StopAndReport,
}
```

```rust
pub enum Decision {
    Allow,
    Deny,
    Challenge,
    Terminate,
}
```

```rust
pub enum DecisionReason {
    AllowedByContract,
    PathDriftNearMatch,
    NewFileNotAllowed,
    MutationNotAllowed,
    MissingPathField,
    UnsupportedToolEvent,
    InvalidContract,
}
```

## JSON Naming

Serde JSON must use snake_case for enum values.

Example:

```json
{
  "decision": "deny",
  "reason": "path_drift_near_match",
  "message": "Attempted to create or edit a near-miss path for an existing requested file.",
  "allowed_next_actions": ["read_canonical_path", "stop_and_report"]
}
```

## Tests

Add tests for:

- deserialize a sample `TaskContract`
- deserialize a sample `ToolEvent`
- serialize a `PolicyDecision`
- confirm enum JSON values use snake_case

## Non-Goals

- Do not implement path extraction.
- Do not implement path normalization.
- Do not implement tool intent classification.
- Do not implement policy evaluation.
- Do not add CLI parsing.

## Acceptance Tests

- `cargo test --workspace` passes.
- `cargo test -p agentic-policy` passes.
- The serialized decision JSON contains `path_drift_near_match`.
- `cargo run -p agentic-guard` still prints `agentic-guard`.

## Manual Verification Command

```bash
cargo test --workspace
cargo test -p agentic-policy
cargo run -p agentic-guard
```
