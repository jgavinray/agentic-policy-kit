# Agentic Policy Kit Architecture

Agentic Policy Kit is a local policy engine that sits inside the agent client
workflow. [FOUNDATION.md](FOUNDATION.md) defines the stable project principles
and ownership boundaries.

The v0 reference topology configures the agent client to use `agentic-os` as
its OpenAI-compatible or Anthropic-compatible model interface. In that setup,
`agentic-os` is in the model traffic path: it receives model requests from the
client, runs deterministic request/context checks, records events, and routes
traffic to the configured LLM provider.

Agentic Policy Kit sits at the client hook boundary. It evaluates proposed local
actions before the client executes tools.

## Runtime Placement

```mermaid
flowchart LR
    User["User request"]
    Client["Agent client"]
    PrepHook["Client pre-model hook"]
    AgenticOS["agentic-os<br/>router, interface, deterministic checks"]
    LLM["LLM provider"]
    PreToolHook["Client pre-tool hook"]
    Policy["Agentic Policy Kit"]
    Tools["Local tools and filesystem"]
    PostToolHook["Client post-tool hook"]

    User --> Client
    Client --> PrepHook
    PrepHook -->|"model request"| AgenticOS
    AgenticOS -->|"routed model request"| LLM
    LLM -->|"model response"| AgenticOS
    AgenticOS -->|"assistant message or tool call"| Client
    Client --> PreToolHook
    PreToolHook -->|"TaskContract + ToolEvent"| Policy
    Policy -->|"allow"| PreToolHook
    PreToolHook --> Tools
    Tools --> PostToolHook
    PostToolHook -->|"tool result and next-turn context"| Client
    PostToolHook -. "tool result and policy telemetry" .-> AgenticOS
    Policy -->|"deny / challenge / terminate"| PreToolHook
    PreToolHook -->|"blocked decision or recovery prompt"| Client
```

There are two distinct control surfaces:

- `agentic-os` owns the model traffic path and pre-LLM deterministic checks.
- Agentic Policy Kit owns local pre-tool enforcement before filesystem or
  command mutation.

The important enforcement boundary is between the returned LLM tool call and
the client's local tool execution. The model proposes. The client enforces.

## Hook Responsibilities

### Client Pre-Model Hook

The client pre-model hook runs before a model request is sent to `agentic-os`.
It can gather the policy context needed for the next agent turn:

- user intent
- current workspace root
- task contract
- optional policy state from earlier decisions
- routing or namespace metadata for `agentic-os`

This hook prepares the client to speak with the model interface, which is
`agentic-os` in the primary integration. It is not the final enforcement point.
The LLM may still drift when `agentic-os` returns a tool call to the client.

### agentic-os Model Interface

`agentic-os` sits between the client and the LLM provider. It can:

- classify requests
- inject or retrieve context
- run deterministic request checks
- record model traffic and agent events
- route requests to the configured LLM

This layer can inform policy, but it does not execute local filesystem tools.

### Client Pre-Tool Hook

The client pre-tool hook runs after `agentic-os` returns an LLM tool call and
before the client executes that call locally. This is the primary local
enforcement point.

The hook builds a `ToolEvent`, calls Agentic Policy Kit with the current
`TaskContract`, and receives a `PolicyDecision`.

Only `allow` lets the client execute the local tool.

### Client Post-Tool Hook

The client post-tool hook runs after an allowed tool call completes. It can
record what happened and prepare the next model interaction through
`agentic-os`:

- tool result
- validation result
- changed paths
- policy decision that allowed the action
- updated policy state
- telemetry for `agentic-os`

The post-tool hook is observational for the completed action. It can inform the
next prompt, `agentic-os` telemetry, and future policy state, but it cannot undo
a mutation that already happened. That is why the client pre-tool hook is the
hard gate.

## Happy Path

```mermaid
sequenceDiagram
    participant User
    participant Client as Agent Client
    participant Prep as Client Pre-model Hook
    participant OS as agentic-os
    participant Model as LLM Provider
    participant PreTool as Client Pre-tool Hook
    participant Policy as Agentic Policy Kit
    participant Tool as Local Tool
    participant PostTool as Client Post-tool Hook

    User->>Client: "Update orchestrator/src/context_ledger.rs"
    Client->>Prep: Prepare request context
    Prep->>OS: Model request plus repo/task metadata
    OS->>OS: Deterministic checks, context, routing
    OS->>Model: Routed model request
    Model-->>OS: Assistant tool call
    OS-->>Client: Edit(file_path="orchestrator/src/context_ledger.rs")
    Client->>PreTool: Proposed tool call
    PreTool->>Policy: Evaluate TaskContract + ToolEvent
    Policy-->>PreTool: allow / allowed_by_contract
    PreTool->>Tool: Execute edit
    Tool-->>PostTool: Tool result
    PostTool-->>OS: Tool result and policy telemetry
    PostTool->>Client: Prepare next model turn
```

On the happy path, Agentic Policy Kit is quiet and deterministic. It does not
route the model request. It confirms that the proposed local action fits the
task contract, and the client executes the action.

## Failure Path: Path Drift

```mermaid
sequenceDiagram
    participant User
    participant Client as Agent Client
    participant Prep as Client Pre-model Hook
    participant OS as agentic-os
    participant Model as LLM Provider
    participant PreTool as Client Pre-tool Hook
    participant Policy as Agentic Policy Kit
    participant Tool as Local Tool

    User->>Client: "Update orchestrator/src/context_ledger.rs"
    Client->>Prep: Prepare request context
    Prep->>OS: Model request plus repo/task metadata
    OS->>OS: Deterministic checks, context, routing
    OS->>Model: Routed model request
    Model-->>OS: Assistant tool call
    OS-->>Client: Write(file_path="orchestrator/src/context_leder.rs")
    Client->>PreTool: Proposed tool call
    PreTool->>Policy: Evaluate TaskContract + ToolEvent
    Policy-->>PreTool: deny / path_drift_near_match
    PreTool-->>Client: Block tool execution and return allowed next actions
    Note over Client,Tool: Local tool is not executed
    Client-->>OS: Policy denial telemetry
    Client->>Prep: Prepare bounded recovery prompt
    Prep->>OS: Denial context plus allowed next actions
    OS->>Model: Routed recovery prompt
```

On the failure path, the local tool never runs. The client can then tell the LLM
what happened in bounded terms, such as:

- the proposed path was denied
- the reason was `path_drift_near_match`
- allowed next actions are `read_canonical_path` or `stop_and_report`

The model does not decide whether the denial was valid. It receives the
decision as an execution constraint from the client through the `agentic-os`
model interface.

## Decision Flow

```mermaid
flowchart TD
    Event["ToolEvent from pre-tool hook"]
    Contract["TaskContract"]
    Normalize["Normalize target path"]
    Classify["Classify tool intent"]
    Compare["Compare intent and path against contract"]
    Allow["allow"]
    Deny["deny"]
    Challenge["challenge"]
    Terminate["terminate"]
    Execute["Client executes tool"]
    Block["Client blocks tool"]
    Recover["Client reports bounded recovery options"]

    Event --> Normalize
    Contract --> Compare
    Normalize --> Classify
    Classify --> Compare
    Compare -->|"within contract"| Allow
    Compare -->|"contract violation"| Deny
    Compare -->|"needs user confirmation"| Challenge
    Compare -->|"hard boundary violation"| Terminate
    Allow --> Execute
    Deny --> Block
    Challenge --> Block
    Terminate --> Block
    Block --> Recover
```

The first implementation only needs `allow` and `deny`. `challenge` and
`terminate` are part of the stable decision vocabulary, but remain reserved
until the evaluator has stateful recovery and confirmation policies.

## What The Policy Engine Owns

Agentic Policy Kit owns:

- parsing task contracts
- parsing tool events
- normalizing paths
- classifying tool intent
- evaluating deterministic policies
- returning structured policy decisions

Agentic Policy Kit does not own:

- model prompting
- tool execution
- user interaction
- telemetry storage
- model routing or remote orchestration
- learned routing

The client owns the workflow. Agentic Policy Kit owns the decision at the
pre-tool boundary.

See [HOOK_INTERFACES.md](HOOK_INTERFACES.md) for the expected Rust API, CLI,
Claude Code, Claude Agent SDK, and OpenCode adapter surfaces.
