# 0003 CLI Evaluate JSON

## Goal

Implement the first `agentic-guard evaluate` command.

The command reads a task contract from `--contract`, reads one canonical
`ToolEvent` JSON object from stdin, and writes one placeholder `PolicyDecision`
JSON object to stdout.

## Files To Create Or Edit

- `crates/agentic-guard/Cargo.toml`
- `crates/agentic-guard/src/main.rs`
- `crates/agentic-policy/src/lib.rs`

## Inherited Requirements

This spec inherits all prior requirements unless explicitly superseded below:

- `crates/agentic-policy/src/lib.rs` must keep `crate_name()` public.
- Canonical types from `0002` must remain public and re-exported.
- Existing manifest and source files must be edited in place.

Do not delete and recreate existing manifest or source files to perform this
change. In particular, do not use `rm -f` on `Cargo.toml` files as a dependency
update strategy.

Do not remove existing library tests while adding the CLI. Preserve the
`crate_name()` test and the canonical type tests from prior specs.

## Supersedes

This spec replaces the `0001` requirement that `cargo run -p agentic-guard`
with no arguments prints only `agentic-guard`.

The new required binary behavior is the `evaluate` subcommand documented below.
The binary crate, its path dependency on `agentic-policy`, and workspace shape
remain required.

## Dependencies

For `agentic-guard`, add:

```toml
anyhow = "1"
clap = { version = "4", features = ["derive"] }
serde_json = "1"
```

## CLI Contract

Supported command:

```bash
agentic-guard evaluate --contract task-contract.json
```

Input:

- `--contract` is required.
- stdin must contain one canonical `ToolEvent` JSON object.

Output:

- stdout contains one canonical `PolicyDecision` JSON object.
- stderr is reserved for human diagnostics.
- exit `0` means the evaluation command succeeded.
- exit non-zero means CLI usage, JSON parsing, file reading, or internal error.

## Placeholder Evaluation

Add an `evaluate` function to `agentic-policy`:

```rust
pub fn evaluate(contract: &TaskContract, event: &ToolEvent) -> PolicyDecision
```

For this spec only, it always returns:

```json
{
  "decision": "allow",
  "reason": "allowed_by_contract",
  "message": "Allowed by placeholder evaluator.",
  "allowed_next_actions": []
}
```

The function must accept both inputs even though it does not inspect them yet.

## Non-Goals

- Do not implement real policy logic.
- Do not extract paths.
- Do not normalize paths.
- Do not classify tool intent.
- Do not add host adapters.

## Acceptance Tests

- `cargo test --workspace` passes.
- Running `agentic-guard evaluate --contract <file>` with valid stdin emits
  valid JSON.
- The emitted JSON has `decision` equal to `allow`.
- Invalid contract JSON exits non-zero.
- Invalid stdin JSON exits non-zero.
- Do not proceed to `0004` until all valid and invalid CLI cases above have
  been run.

## Manual Verification Command

```bash
cargo test --workspace
printf '%s\n' '{"schema_version":1,"task_kind":"source_update","canonical_paths":["x.rs"],"allowed_mutations":["update_existing_file"],"recovery":{"allowed_next_actions":["read_canonical_path","stop_and_report"]}}' \
  > /tmp/agentic-policy-contract.json
printf '%s\n' '{"phase":"pre_tool_use","tool_name":"Write","tool_input":{"file_path":"x.rs"},"cwd":"."}' \
  | cargo run -p agentic-guard -- evaluate --contract /tmp/agentic-policy-contract.json
printf '%s\n' '{bad json' > /tmp/agentic-policy-bad-contract.json
printf '%s\n' '{"phase":"pre_tool_use","tool_name":"Write","tool_input":{"file_path":"x.rs"},"cwd":"."}' \
  | cargo run -p agentic-guard -- evaluate --contract /tmp/agentic-policy-bad-contract.json
printf '%s\n' '{bad json' \
  | cargo run -p agentic-guard -- evaluate --contract /tmp/agentic-policy-contract.json
```
