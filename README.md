# Agentic Policy Kit

Agentic Policy Kit is a deterministic policy runtime for LLM coding agents.

It sits between an agent client and the tools that can read, write, execute, or
mutate local state. The model may propose an action, but a client-side hook asks
Agentic Policy Kit whether that action is allowed before the tool runs.

The goal is to let agents explore productively while preventing them from
violating the user's task intent.

## Why This Exists

Prompting can guide an agent, but it cannot reliably enforce behavior at the
moment a tool call is about to run.

This project comes from repeated failures observed while building
`agentic-os`, a local-first runtime and control plane for coding agents. A
typical failure looked like this:

1. The user gave an exact existing path, such as
   `orchestrator/src/context_ledger.rs`.
2. The agent initially read or referenced that path correctly.
3. During editing or recovery, the agent drifted to a near-miss path, such as
   `orchestrator/src/context_leder.rs`.
4. The proposed tool call would create or target the wrong file.
5. Existing procedural hooks could sometimes block the action, but the agent
   often responded by retrying creatively instead of returning to the canonical
   path.

The lesson is simple:

```text
LLMs propose actions.
Agent clients execute actions.
Policy enforcement belongs between those two steps.
```

Agentic Policy Kit is that enforcement layer.

## What It Does

Agentic Policy Kit evaluates proposed tool actions against a compact task
contract. It classifies what the agent is trying to do, compares that action to
the user's intent, and returns a deterministic decision:

- `allow`: the action is within the task contract.
- `deny`: the action violates the contract and must not run.
- `challenge`: the action needs explicit user or client confirmation.
- `terminate`: the agent has violated a hard boundary and the current attempt
  stops.

Every decision must include a machine-readable reason so clients can act on it,
log it, test it, and report it upstream.

See [docs/FOUNDATION.md](docs/FOUNDATION.md) for the stable project principles,
ownership boundaries, and evolution rules.

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for the client,
`agentic-os`, hook, LLM, and tool workflow on both the happy path and failure
path.

See [docs/HOOK_INTERFACES.md](docs/HOOK_INTERFACES.md) for the Rust API,
CLI, Claude Code, Claude Agent SDK, and OpenCode hook adapter boundaries.

See [docs/implementation/README.md](docs/implementation/README.md) for ordered
feature-set implementation plans, starting with the path drift guardrail MVP.

## First Policy

The first policy is path drift detection.

Given a task contract that says the agent is expected to update an existing
canonical path:

```json
{
  "task_kind": "source_update",
  "canonical_paths": ["orchestrator/src/context_ledger.rs"],
  "allowed_mutations": ["update_existing_file"]
}
```

And a proposed tool event:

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

The policy engine detects that:

- the proposed path is not the canonical path
- the operation would create or target a new file
- a near-match canonical path exists
- the task expected updating an existing file

The correct decision is `deny` before any filesystem mutation happens:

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

## Core Concepts

### Task Contract

A task contract is a compact description of what the user asked for and what
classes of action are allowed. It is not a giant static file allowlist.

Examples of task kinds:

- `readonly_calibration`
- `recovery_only`
- `scoped_implementation`
- `source_update`
- `skill_update`
- `dependency_change`
- `schema_change`

### Tool Event

A tool event is a structured record of what the agent is trying to do.

Examples:

- read a file
- edit an existing file
- write a new file
- run a command
- restore files
- modify dependency metadata
- report completion

### Tool Intent

Tool intent is the deterministic classification of a tool event.

Examples:

- `read_existing_file`
- `update_existing_file`
- `create_new_file`
- `recovery_restore`
- `dependency_change`
- `schema_change`
- `validation_run`
- `completion_claim`

### Policy Decision

A policy decision is the result of evaluating tool intent against the task
contract and current policy state.

The decision is small, structured, and stable enough for hooks, tests,
telemetry, and orchestration layers to consume.

## Intended Shape

This repository starts small:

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

The first implementation target is a Rust CLI:

```bash
agentic-guard evaluate --contract task-contract.json
```

The CLI reads a tool event JSON object from stdin and writes a policy decision
JSON object to stdout.

## Install Claude Code Hook

Build and install the guard binary, copy a starter task contract into a target
project, and merge the Claude Code `PreToolUse` hook with:

```bash
scripts/install-claude-code-hook.sh --project /path/to/project
```

By default, the script writes project-local machine settings to
`.claude/settings.local.json`, installs the binary at
`$HOME/.local/bin/agentic-guard`, and creates
`.agentic-policy/task-contract.json`.

Edit the task contract for the actual task before relying on the hook.

## Relationship To agentic-os

`agentic-os` remains the model interface, router, control plane, and event
ledger. In the primary deployment, the agent client sends model traffic to
`agentic-os`; `agentic-os` classifies requests, manages memory and context,
runs deterministic request checks, records events, exposes metrics, and routes
traffic to the configured LLM provider.

Agentic Policy Kit is different: it is the local enforcement component that a
client-side hook calls before executing a proposed tool action.

The intended flow is:

```text
agent client sends model request to agentic-os
agentic-os runs deterministic checks and routes to the LLM
agentic-os returns the LLM response or proposed tool call to the client
client pre-tool hook calls Agentic Policy Kit
Agentic Policy Kit returns allow, deny, challenge, or terminate
client executes the local tool only if allowed
policy event can be reported back to agentic-os
```

`agentic-os` coordinates and observes the model path. The client-side hook
enforces local tool execution.

## Non-Goals

Agentic Policy Kit is not:

- an LLM agent framework
- a prompt library
- a replacement for Superpowers
- a replacement for GateGuard or ECC hooks
- a training system
- a remote orchestrator
- a general sandbox

It is a small deterministic policy layer that existing clients and hooks can
call.

## Design Principles

- Deterministic first.
- Local enforcement first.
- Structured inputs and outputs.
- Machine-readable reasons for every decision.
- Narrow recovery paths after violations.
- No LLM self-reporting for enforcement decisions.
- Start with concrete failures before designing a broad policy language.
