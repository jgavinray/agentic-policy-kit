# Agentic Policy Kit Initial Specification

## Status

This is the initial project specification. It is subordinate to
[FOUNDATION.md](FOUNDATION.md), which defines the stable principles and
ownership boundaries for the project.

This spec defines the first useful slice of Agentic Policy Kit: a deterministic
pre-tool policy evaluator for LLM coding agents, implemented as a Rust library
plus a small CLI.

The first policy is intentionally narrow: detect path drift before a proposed
tool call can create or mutate the wrong file.

## Problem

LLM coding agents do not execute tools directly. They propose tool calls, and
agent clients execute those calls.

Prompt instructions can guide the model, but they cannot reliably enforce task
boundaries at the moment a tool call is about to run. This creates a concrete
failure mode:

1. The user names an exact existing file, such as
   `orchestrator/src/context_ledger.rs`.
2. The agent initially uses the path correctly.
3. During editing or recovery, the agent drifts to a near-miss path, such as
   `orchestrator/src/context_leder.rs`.
4. The client is about to execute a write or edit against the wrong path.

The policy runtime exists to stop that action before filesystem mutation.

## Goal

Agentic Policy Kit provides deterministic, local, hook-compatible policy
evaluation for proposed agent tool actions.

Given:

- a task contract
- a tool event
- execution context
- local filesystem facts needed by the policy

It returns:

- `allow`
- `deny`
- `challenge`
- `terminate`

Every decision must include a machine-readable reason.

## Non-Goals

Agentic Policy Kit is not:

- an LLM agent framework
- a prompt library
- a remote orchestrator
- a training system
- a general sandbox
- a replacement for Superpowers
- a replacement for GateGuard or ECC hooks

The first version does not include a server, learned policy, network calls, or a
broad policy language.

## Architecture Boundary

The v0 reference deployment sends model traffic from the agent client to
`agentic-os`. `agentic-os` routes that traffic to the configured LLM while
running its own deterministic request checks and context logic.

Agentic Policy Kit's enforcement boundary is the client-side pre-tool hook:

```text
client sends model request to agentic-os
agentic-os routes request to LLM
agentic-os returns LLM tool call to client
client hook builds tool event
client hook calls Agentic Policy Kit
Agentic Policy Kit evaluates task contract and tool event
client executes the tool only when the decision is allow
```

`agentic-os` remains the model interface, control plane, and event ledger.
Agentic Policy Kit is the local enforcement component that prevents unsafe tool
execution after a model response and before local mutation.

The workflow is diagrammed in [ARCHITECTURE.md](ARCHITECTURE.md), including the
pre-model preparation hook, pre-tool enforcement hook, post-tool observation
hook, happy path, and failure path.

Host hook adapter boundaries are defined in
[HOOK_INTERFACES.md](HOOK_INTERFACES.md).

The first implementation is broken into ordered, testable feature-set slices in
[implementation/](implementation/).

## Core Types

### Task Contract

A task contract describes what the user asked for and what classes of action are
allowed.

Initial shape:

```json
{
  "task_kind": "source_update",
  "canonical_paths": ["orchestrator/src/context_ledger.rs"],
  "allowed_mutations": ["update_existing_file"],
  "recovery": {
    "allowed_next_actions": ["read_canonical_path", "stop_and_report"]
  }
}
```

Initial task kinds:

- `readonly_calibration`
- `recovery_only`
- `scoped_implementation`
- `source_update`
- `skill_update`
- `dependency_change`
- `schema_change`

Initial mutation classes:

- `read_existing_file`
- `update_existing_file`
- `create_new_file`
- `run_command`
- `validation_run`
- `completion_claim`

### Tool Event

A tool event describes the tool action the agent client is about to execute.

Initial shape:

```json
{
  "phase": "pre_tool_use",
  "tool_name": "Write",
  "tool_input": {
    "file_path": "orchestrator/src/context_leder.rs"
  },
  "cwd": "/workspace/project"
}
```

The initial implementation only needs to understand basic file path fields used
by common coding-agent tools:

- `file_path`
- `path`
- `filename`

### Execution Context

Execution context describes runtime facts that are not owned by the task
contract but are needed for strictness overlays and observability.

Initial shape:

```json
{
  "session_id": "session-123",
  "tool_use_id": "toolu-123",
  "model_id": "qwen36-35b-heretic",
  "model_profile": "low_parameter",
  "trust_tier": "strict",
  "router": "agentic-os",
  "attempt_index": 1
}
```

The first implementation may omit execution context from the evaluator API, but
the canonical design treats policy evaluation as:

```text
TaskContract + ToolEvent + ExecutionContext + filesystem facts -> PolicyDecision
```

Unknown models and missing profiles default to the strictest applicable local
policy overlay.

### Tool Intent

Tool intent is a deterministic classification of a tool event.

Initial intents:

- `read_existing_file`
- `update_existing_file`
- `create_new_file`
- `unknown_file_operation`
- `unknown_tool_operation`

The first implementation can infer intent from the tool name, the target path,
and whether that path exists under the event `cwd`.

### Policy Decision

Initial shape:

```json
{
  "decision": "deny",
  "reason": "path_drift_near_match",
  "message": "Attempted to create or edit a near-miss path for an existing requested file.",
  "allowed_next_actions": [
    "read_canonical_path",
    "stop_and_report"
  ]
}
```

Initial decisions:

- `allow`
- `deny`
- `challenge`
- `terminate`

Initial reasons:

- `allowed_by_contract`
- `path_drift_near_match`
- `new_file_not_allowed`
- `mutation_not_allowed`
- `missing_path_field`
- `unsupported_tool_event`
- `invalid_contract`

## First Policy: Path Drift Detection

Path drift detection denies a proposed file operation when all of the following
are true:

1. The task contract expects work on one or more canonical paths.
2. The tool event targets a path that is not one of those canonical paths.
3. The tool event appears to create or mutate a file.
4. The target path does not exist, or would be treated as a new file by the
   client tool.
5. The target path is a near match for a canonical path.

The policy denies before the tool runs.

Allowed recovery is narrow:

- read the canonical path
- stop and report failure

Repeated invalid recovery can become a `terminate` policy later. It is out of
scope for the first slice unless the simpler stateless policy is already done.

## Baseline Destructive-Action Policy

These baseline rules apply across policy features:

1. Deleting and recreating an existing source, manifest, documentation, or hook
   file is not equivalent to editing that file.
2. Shell deletion commands such as `rm`, destructive moves, and overwrite
   workflows must be denied unless the current task contract explicitly allows
   deletion of the exact target path.
3. Protected project files, including `Cargo.toml`, `Cargo.lock`, README files,
   spec documents, and hook configuration files, must be edited in place unless
   a spec explicitly says otherwise.
4. A hook block or user rejection is not permission to retry the same outcome
   through a different tool. The adapter must record the block and return a
   bounded recovery action.
5. Prior implementation-slice requirements remain active unless a later slice
   explicitly documents which requirement it supersedes.

These rules are intentionally model-agnostic. A low-capability model may receive
stricter overlays, but no model receives weaker destructive-action protection.

## Tool Lifecycle Observability

The client hook adapter must treat every proposed tool action as an observable
event, even if the tool never executes.

Initial lifecycle events:

- `tool_proposed`
- `policy_evaluated`
- `tool_allowed`
- `tool_denied`
- `tool_challenged`
- `hook_blocked`
- `user_rejected`
- `tool_executed`
- `tool_failed`

Lifecycle events should share correlation fields:

```json
{
  "session_id": "session-123",
  "tool_use_id": "toolu-123",
  "policy_decision_id": "decision-123",
  "repo": "agentic-policy-kit",
  "model_id": "qwen36-35b-heretic",
  "model_profile": "low_parameter",
  "cwd": "/workspace/project",
  "tool_name": "Bash",
  "decision": "deny",
  "reason": "destructive_action_not_allowed"
}
```

`agentic-os` is the reference event ledger. Client adapters should report
lifecycle events to its `/events/append` endpoint when configured. Policy
evaluation must still happen locally and deterministically; event delivery is
telemetry and must not be required for enforcement.

If `agentic-os` is unavailable, the adapter should keep a local append-only
write-ahead event log and flush it later. A telemetry outage must not turn a
deny into an allow.

## Near-Match Rules

The initial near-match implementation is deterministic and conservative.

It compares normalized relative paths against canonical paths from the task
contract. The first version may use edit distance with a small threshold, plus
exact parent-directory similarity, to avoid flagging unrelated files.

Example deny:

```text
canonical: orchestrator/src/context_ledger.rs
proposed:  orchestrator/src/context_leder.rs
decision:  deny
reason:    path_drift_near_match
```

Example allow:

```text
canonical: orchestrator/src/context_ledger.rs
proposed:  orchestrator/src/context_ledger.rs
decision:  allow
reason:    allowed_by_contract
```

## CLI Contract

The first executable is `agentic-guard`.

Command:

```bash
agentic-guard evaluate --contract task-contract.json
```

Input:

- read one JSON tool event from stdin
- load one JSON task contract from `--contract`

Output:

- write one JSON policy decision to stdout
- write human-oriented diagnostics to stderr only
- exit `0` when evaluation succeeds, even if the decision is `deny`
- exit non-zero only for invalid CLI usage, invalid JSON, unreadable files, or
  internal errors

## Initial Repository Shape

```text
README.md
docs/
  ARCHITECTURE.md
  FOUNDATION.md
  HOOK_INTERFACES.md
  SPEC.md
  implementation/
crates/
  agentic-policy/
  agentic-guard/
examples/
  path-drift/
fixtures/
```

`agentic-policy` contains the reusable evaluator. `agentic-guard` is a thin CLI
wrapper around that evaluator.

## Design Principles

- Deterministic first.
- Local enforcement first.
- Small, structured JSON contracts.
- Stable, machine-readable decision reasons.
- No LLM self-reporting for enforcement decisions.
- No network dependency in the policy evaluation path.
- Concrete failure modes before broad policy language design.
