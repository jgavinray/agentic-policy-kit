# Implementation Plans

This directory contains ordered feature-set implementation plans.

Each feature set is broken into small micro-specs that can be implemented by a
constrained coding agent one step at a time. A feature set must define its own
scope, non-goals, completion criteria, and verification commands.

## Feature Sets

1. [Feature 001: Path Drift Guardrail MVP](feature-001-path-drift-mvp/README.md)

## Rules

- Implement feature sets in order unless a later feature is explicitly
  independent.
- Implement micro-specs inside a feature set in numerical order.
- Do not add behavior outside the current micro-spec.
- Do not place host-specific adapter logic in `agentic-policy`.
- Do not call an LLM from the evaluator.
- Do not add network access to policy evaluation.

