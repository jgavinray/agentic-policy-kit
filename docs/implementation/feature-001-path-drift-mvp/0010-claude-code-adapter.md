# 0010 Claude Code Adapter

## Goal

Add the first host adapter: Claude Code `PreToolUse`.

The adapter translates Claude Code hook JSON into a canonical `ToolEvent`, calls
the existing evaluator, and translates the canonical `PolicyDecision` into
Claude Code hook output.

## Files To Create Or Edit

- `crates/agentic-guard/src/main.rs`
- `crates/agentic-guard/src/claude_code.rs`
- `crates/agentic-guard/Cargo.toml`
- `fixtures/claude-code/`

## Inherited Requirements

This spec inherits all prior requirements unless explicitly superseded. Adding
the Claude Code adapter must not change canonical evaluator behavior, fixture
expectations, or the existing `evaluate` CLI contract.

Do not delete and recreate existing manifest, source, documentation, or fixture
files to perform this change. Edit existing files in place.

Do not change canonical evaluator behavior in this spec. Adapter code translates
host JSON to canonical JSON and canonical decisions back to host output only.

## Command

Add:

```bash
agentic-guard hook claude-code pre-tool-use --contract task-contract.json
```

## Input

The command reads Claude Code hook JSON from stdin.

Minimum supported input:

```json
{
  "hook_event_name": "PreToolUse",
  "tool_name": "Write",
  "tool_input": {
    "file_path": "orchestrator/src/context_leder.rs"
  },
  "cwd": "/workspace/project"
}
```

If `cwd` is not present, the adapter may use the current process working
directory.

## Output Mapping

Canonical `allow` maps to:

```json
{}
```

Canonical `deny` maps to:

```json
{
  "hookSpecificOutput": {
    "hookEventName": "PreToolUse",
    "permissionDecision": "deny",
    "permissionDecisionReason": "path_drift_near_match: Attempted to create or edit a near-miss path for an existing requested file."
  }
}
```

The adapter exits `0` for both `allow` and `deny`, because both are successful
policy evaluations.

Invalid JSON, invalid contract, unreadable files, and internal errors exit
non-zero.

## Fixtures

Create:

```text
fixtures/claude-code/
  deny-context-leder-pre-tool-use.json
  expected-deny-context-leder-output.json
```

The input fixture may use `__WORKSPACE__` for `cwd`.

## Non-Goals

- Do not implement Claude Code `PostToolUse`.
- Do not implement Claude Agent SDK hooks.
- Do not implement OpenCode hooks.
- Do not add new policy logic.
- Do not map `challenge` or `terminate` yet.

## Acceptance Tests

- `cargo test --workspace` passes.
- Claude Code adapter denial fixture emits exact expected JSON.
- The adapter exits `0` for policy deny.
- The adapter exits non-zero for invalid stdin JSON.
- Adapter test output must execute at least one Claude Code adapter test. If the
  output says `running 0 tests` for adapter coverage, this spec is not complete.
- Prior filtered tests for `path`, `normalize`, `intent`, `near_match`,
  `policy`, and `fixture` still pass and run tests.

## Manual Verification Command

```bash
cargo test -p agentic-guard claude_code
cargo test -p agentic-policy fixture
cargo test -p agentic-policy path
cargo test -p agentic-policy normalize
cargo test -p agentic-policy intent
cargo test -p agentic-policy near_match
cargo test -p agentic-policy policy
cargo test --workspace
```
