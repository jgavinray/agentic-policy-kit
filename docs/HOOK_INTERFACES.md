# Hook Interfaces

Agentic Policy Kit exposes one stable policy interface and multiple thin host
adapters. [FOUNDATION.md](FOUNDATION.md) defines the stable project principles
and ownership boundaries.

The policy engine must not bake Claude Code, OpenCode, or any other client
protocol into the core evaluator. Each host adapter translates from the host
hook payload into Agentic Policy Kit's canonical `ToolEvent`, calls the Rust
evaluator, and translates the canonical `PolicyDecision` back into the host's
expected hook response.

## Interface Layers

```text
host hook payload
  -> host adapter
  -> canonical ToolEvent
  -> canonical ExecutionContext
  -> agentic-policy Rust evaluator
  -> canonical PolicyDecision
  -> optional agentic-os event append
  -> host adapter
  -> host hook response
```

## Rust Library API

The durable core is a Rust library crate:

```text
crates/agentic-policy
```

The library owns:

- task contract types
- tool event types
- policy decision types
- path normalization
- tool intent classification
- policy evaluation

The first useful API shape is:

```rust
pub fn evaluate(contract: &TaskContract, event: &ToolEvent) -> PolicyDecision;
```

The API is independent of any one hook host. Host-specific fields are normalized
before calling the evaluator.

The long-term API may also accept `ExecutionContext`:

```rust
pub fn evaluate(
    contract: &TaskContract,
    event: &ToolEvent,
    context: &ExecutionContext,
) -> PolicyDecision;
```

Execution context carries runtime facts such as model identifier, model profile,
trust tier, session identifier, tool-use identifier, attempt index, and router.
It may select stricter policy overlays, but it must not relax baseline safety
rules.

## Canonical CLI

The first executable is:

```text
crates/agentic-guard
```

The canonical evaluator command is:

```bash
agentic-guard evaluate --contract task-contract.json
```

Input:

- reads one canonical `ToolEvent` JSON object from stdin
- loads one `TaskContract` JSON object from `--contract`

Output:

- writes one canonical `PolicyDecision` JSON object to stdout
- writes diagnostics to stderr only
- exits `0` when evaluation succeeds, even if the decision is `deny`
- exits non-zero only for invalid CLI usage, invalid JSON, unreadable files, or
  internal errors

This command is the lowest-common-denominator integration path. Any hook system
that can run a process and pass JSON through stdin/stdout can use it.

## Host Adapter Commands

Host adapter commands are thin wrappers around the canonical
evaluator:

```bash
agentic-guard hook claude-code pre-tool-use --contract task-contract.json
agentic-guard hook opencode tool-execute-before --contract task-contract.json
```

These commands:

1. read the host hook payload from stdin
2. convert it to a canonical `ToolEvent`
3. derive canonical `ExecutionContext` where the host provides enough data
4. call the Rust evaluator
5. append lifecycle events to `agentic-os` when telemetry is configured
6. convert the canonical `PolicyDecision` to the host hook response

Host adapters contain protocol mapping only. They must not implement policy.

## Event Reporting Contract

The hook adapter is responsible for reporting what happened at the client
execution boundary. A proposed tool action must be observable even when the tool
never executes.

Lifecycle event names:

- `tool_proposed`
- `policy_evaluated`
- `tool_allowed`
- `tool_denied`
- `tool_challenged`
- `hook_blocked`
- `user_rejected`
- `tool_executed`
- `tool_failed`

When configured, adapters report lifecycle events to the `agentic-os`
`/events/append` endpoint. The reference base URL is environment-driven, for
example:

```bash
AGENTIC_OS_BASE_URL=http://hyper01:8088
```

Event delivery is telemetry. The policy decision must remain local and
deterministic if `agentic-os` is unavailable.

If delivery fails, adapters should append the same event to a local write-ahead
JSONL log and flush it later. The log must be append-only. A telemetry failure
must not convert a `deny` decision into `allow`.

Minimum correlation fields:

```json
{
  "session_id": "session-123",
  "tool_use_id": "toolu-123",
  "policy_decision_id": "decision-123",
  "repo": "agentic-policy-kit",
  "model_id": "qwen36-35b-heretic",
  "model_profile": "low_parameter",
  "trust_tier": "strict",
  "router": "agentic-os",
  "cwd": "/workspace/project",
  "tool_name": "Bash",
  "decision": "deny",
  "reason": "destructive_action_not_allowed"
}
```

Adapters should redact secrets before reporting events. They should preserve
tool path fields and command shape because those facts are necessary for
auditing policy decisions.

## Claude Code Filesystem Hook

Claude Code command hooks can run any executable. They do not require Python.
A Rust binary is suitable as long as it reads JSON from stdin and writes the
expected hook JSON to stdout.

Expected adapter:

```bash
agentic-guard hook claude-code pre-tool-use --contract task-contract.json
```

Input shape to normalize:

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

Canonical `deny` maps to a Claude Code PreToolUse permission denial:

```json
{
  "hookSpecificOutput": {
    "hookEventName": "PreToolUse",
    "permissionDecision": "deny",
    "permissionDecisionReason": "path_drift_near_match: Attempted to create or edit a near-miss path for an existing requested file."
  }
}
```

Canonical `allow` produces an empty JSON object or an explicit allow, depending
on the adapter mode:

```json
{}
```

The first adapter uses the explicit JSON permission path for denials instead of
relying on non-zero exit status. A denied policy decision is a successful
evaluation, so the adapter exits `0`.

## Claude Agent SDK Hook

The Claude Agent SDK supports programmatic hooks in Python and TypeScript. Those
hooks can either:

- call `agentic-guard evaluate` or a Claude-specific adapter command
- bind to the Rust library later through FFI, WASM, or a native extension

Programmatic SDK hooks follow the same boundary:

```text
SDK HookInput -> canonical ToolEvent -> Rust evaluator -> SDK hook response
```

The SDK hook must not reimplement policy logic in Python or TypeScript.

## OpenCode Plugin Hook

OpenCode exposes hooks through JavaScript/TypeScript plugins. The policy engine
does not need to be TypeScript, but the OpenCode adapter is TypeScript.

Expected adapter shape:

```text
adapters/opencode
```

The OpenCode plugin subscribes to `tool.execute.before`, converts the OpenCode
tool payload into a canonical `ToolEvent`, calls the Rust CLI, and throws or
otherwise blocks according to OpenCode's plugin behavior when the decision is
not `allow`.

Example adapter sketch:

```ts
export const AgenticPolicyKit = async ({ $, directory, worktree }) => {
  return {
    "tool.execute.before": async (input, output) => {
      const event = normalizeOpenCodeToolEvent(input, output, directory, worktree)
      const decision = await runAgenticGuard(event)

      if (decision.decision !== "allow") {
        throw new Error(`${decision.reason}: ${decision.message}`)
      }
    },
  }
}
```

OpenCode's file-modifying tools need host-specific normalization. In particular,
`apply_patch` uses `patchText`; paths are embedded in patch marker lines rather
than a single `filePath` argument.

## Decision Mapping

Canonical decisions map to hosts as follows:

| Canonical decision | Claude Code filesystem hook | Claude SDK hook | OpenCode plugin |
| --- | --- | --- | --- |
| `allow` | `{}` or explicit allow | `{}` | return normally |
| `deny` | `permissionDecision: "deny"` | block/deny response | throw or block |
| `challenge` | `permissionDecision: "ask"` | ask/defer if supported | require approval if supported |
| `terminate` | deny plus stop-oriented reason | interrupt/block if supported | throw/block and mark terminal |

The first implementation supports only `allow` and `deny`. `challenge` and
`terminate` remain reserved canonical decisions until confirmation and stateful
recovery policies exist.

## Versioned External References

These links are pinned to specific commits, not moving `latest` documentation
URLs.

- Claude Code plugin hook development source, commit
  `39e853e4074d90f27afdfb7ea601e0fc378bd0c5`:
  <https://github.com/anthropics/claude-code/blob/39e853e4074d90f27afdfb7ea601e0fc378bd0c5/plugins/plugin-dev/skills/hook-development/SKILL.md>
- Claude Agent SDK Python hook input/output types, commit
  `9970096819736708f9614e3b888bc9576fc47c29`:
  <https://github.com/anthropics/claude-agent-sdk-python/blob/9970096819736708f9614e3b888bc9576fc47c29/src/claude_agent_sdk/types.py>
- OpenCode plugin documentation source, commit
  `0cf99cf5f961eba7ae74f94ba5475f807393840a`:
  <https://github.com/anomalyco/opencode/blob/0cf99cf5f961eba7ae74f94ba5475f807393840a/packages/web/src/content/docs/plugins.mdx>
- OpenCode tools documentation source, commit
  `0cf99cf5f961eba7ae74f94ba5475f807393840a`:
  <https://github.com/anomalyco/opencode/blob/0cf99cf5f961eba7ae74f94ba5475f807393840a/packages/web/src/content/docs/tools.mdx>

The public web docs for Claude Code and OpenCode may move over time. Use these
commit-addressed source links when validating adapter behavior.
