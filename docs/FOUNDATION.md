# Agentic Policy Kit Foundation

This document captures the stable foundation for Agentic Policy Kit. The project
can evolve, but implementations, specs, adapters, and examples must preserve
these boundaries unless this document is intentionally revised.

## Core Purpose

Agentic Policy Kit is a deterministic local policy engine for LLM coding
agents.

Its purpose is to decide whether a proposed local tool action is allowed before
the client executes that action.

The core problem is not that agents lack instructions. The core problem is that
instructions are not enforcement. The policy engine exists at the execution
boundary where a proposed action can still be stopped.

## Reference Integration

The v0 reference integration is:

```text
agent client -> agentic-os -> LLM provider -> agentic-os -> agent client
agent client pre-tool hook -> Agentic Policy Kit -> local tool execution gate
```

In this integration:

- `agentic-os` is the model interface and router.
- `agentic-os` runs deterministic request/context checks before model traffic is
  routed to the LLM provider.
- The agent client receives the model response or proposed tool call from
  `agentic-os`.
- Agentic Policy Kit runs locally in the client hook path before the client
  executes filesystem, shell, or other state-mutating tools.

The policy engine must not depend on being hosted inside `agentic-os`. It must
be usable by any client that can provide a task contract and a tool event before
tool execution.

## Stable Invariants

These invariants define the product.

1. **The model proposes; the client executes.**
   LLMs do not mutate local state by themselves. Agent clients execute tool
   calls on their behalf.

2. **Policy enforcement belongs before local mutation.**
   The hard gate is between a proposed tool call and client tool execution.
   Post-tool hooks can observe, record, and prepare the next interaction, but
   they cannot prevent a mutation that already happened.

3. **The core evaluator is deterministic.**
   Given the same task contract, tool event, policy state, and filesystem facts,
   the evaluator must return the same decision. The core evaluator must not call
   an LLM.

4. **The core evaluator is local.**
   Policy evaluation must not require network access. Host adapters may report
   telemetry after evaluation, but telemetry is not part of the decision.

5. **The core owns canonical policy semantics.**
   Task contracts, tool events, tool intent, policy decisions, and
   machine-readable reasons belong to Agentic Policy Kit.

6. **Host adapters translate; they do not decide.**
   Claude Code, Claude Agent SDK, OpenCode, and future adapters must translate
   host hook payloads into canonical inputs and translate canonical decisions
   back into host responses. They must not reimplement policy logic.

7. **A deny decision is a successful evaluation.**
   `deny` means the policy engine worked and prevented an action. It is not a
   CLI/runtime error. CLI adapters exit successfully after producing a valid
   deny response.

8. **Every decision has a machine-readable reason.**
   Clients, tests, telemetry, and recovery logic must be able to consume policy
   decisions without parsing prose.

9. **Recovery after denial is narrow.**
   A denial returns bounded next actions, such as reading the canonical path or
   stopping and reporting failure. The denied model must not be asked to
   creatively recover.

10. **External hook protocols are versioned inputs.**
    Host hook behavior must be documented against pinned upstream references.
    Moving public documentation URLs are useful for readers, but not sufficient
    as implementation references.

11. **A proposed action is observable even when it never executes.**
    Tool proposals, policy decisions, hook blocks, user rejections, execution
    failures, and successful executions are distinct events. A tool action does
    not need to mutate local state before it becomes worth recording.

12. **Delete-to-edit is not a neutral edit strategy.**
    Deleting and recreating an existing source, manifest, documentation, or
    hook file is a destructive operation. It must be denied unless the current
    task contract explicitly allows deletion of that exact file.

13. **Implementation slices are cumulative.**
    A later implementation slice inherits all prior file-shape, public API, and
    acceptance requirements unless the later slice explicitly documents a
    supersession.

14. **Model capability can change strictness, not core safety.**
    Baseline safety policies apply to every model. Model identity, model
    profile, trust tier, task risk, and attempt count may select stricter
    overlays, but they must not relax destructive-action protections.

## Ownership Boundaries

### agentic-os Owns The Model Path

`agentic-os` owns:

- model API compatibility
- request routing
- request classification
- memory and context injection
- deterministic pre-LLM checks
- event ledger storage
- metrics and telemetry ingestion

`agentic-os` may emit task contracts and may receive policy events, but it does
not execute local filesystem tools in the reference integration.

### Agentic Policy Kit Owns The Local Policy Decision

Agentic Policy Kit owns:

- parsing canonical task contracts
- parsing canonical execution context
- parsing canonical tool events
- normalizing local paths
- classifying local tool intent
- evaluating deterministic local policy
- returning canonical policy decisions

It does not own:

- model routing
- prompt generation
- local tool execution
- user interaction
- telemetry storage
- learned routing

### The Agent Client Owns The Workflow

The agent client owns:

- invoking pre-model, pre-tool, and post-tool hooks
- sending model traffic to `agentic-os`
- executing or blocking local tools
- presenting challenge/denial information to the user or model
- deciding how to continue after a policy response

## Canonical Terms

### Task Contract

A compact structured description of the user's task intent, allowed mutation
classes, canonical paths, recovery rules, and success requirements.

The task contract is not a prompt and not a giant static allowlist.

### Tool Event

A structured record of the local tool action the client is about to execute.

The tool event is built by the client hook after a model response and before
local tool execution.

### Execution Context

A structured record of runtime facts that are not part of the user's task but
may affect policy strictness or observability, such as model identifier, model
profile, trust tier, session identifier, attempt index, and router.

Execution context can select stricter policy overlays. It must not weaken the
baseline safety invariants.

### Tool Intent

A deterministic classification of what the proposed tool event would do, such
as `read_existing_file`, `update_existing_file`, or `create_new_file`.

### Policy Decision

A structured decision returned by the evaluator:

- `allow`
- `deny`
- `challenge`
- `terminate`

The v0 implementation only needs to execute `allow` and `deny`. `challenge` and
`terminate` are reserved canonical outcomes for confirmation and stateful
recovery policies.

## First Policy Commitment

The first policy is path drift detection.

The evaluator must deny a proposed file mutation when a task contract expects
work on a canonical existing path and the proposed tool event targets a
near-match path that would create or mutate the wrong file.

The motivating example is:

```text
canonical: orchestrator/src/context_ledger.rs
proposed:  orchestrator/src/context_leder.rs
decision:  deny
reason:    path_drift_near_match
```

The denial must happen before filesystem mutation.

## Evolution Rules

The project can evolve by adding:

- more policy rules
- more host adapters
- richer task contracts
- stateful recovery tracking
- challenge and terminate behavior
- telemetry integrations

Evolution must preserve the stable invariants above. Breaking changes to
canonical schemas or decision semantics require an explicit schema or policy
version bump and documentation updates.

## Documentation Roles

- `FOUNDATION.md` defines stable principles and ownership boundaries.
- `SPEC.md` defines canonical schemas and v0 behavior.
- `ARCHITECTURE.md` diagrams the reference workflow.
- `HOOK_INTERFACES.md` defines host adapter boundaries and pinned external
  references.
- `implementation/` breaks feature sets into ordered, testable slices.
- `README.md` explains the project at a high level.
