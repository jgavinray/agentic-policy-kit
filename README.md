# Agentic Policy Kit

Agentic Policy Kit is a deterministic policy and guardrail runtime for LLM coding agents.

It is designed to sit between an agent client and the tools that mutate local state. The LLM may propose actions, but the client-side hook asks Agentic Policy Kit whether the action is allowed before the action runs.

The goal is simple:

> Let agents explore freely, but prevent them from violating task intent.

## Why This Exists

Modern coding agents are powerful, but they fail in predictable ways:

- mistyping exact file paths
- creating new files when asked to update existing files
- expanding scope after a narrow request
- editing dependency, CI, schema, or config files without permission
- retrying the same failed recovery path
- claiming success without running validation
- continuing after the user explicitly says stop

Prompting alone does not reliably prevent these failures. Skills and instructions help, but the final enforcement point must be deterministic.

Agentic Policy Kit provides that enforcement layer.

## Core Idea

The LLM does not execute tools directly.

```text
LLM proposes tool call
Client intercepts with PreToolUse hook
Agentic Policy Kit evaluates the event
Client executes the tool only if allowed
