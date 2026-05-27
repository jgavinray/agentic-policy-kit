# 0001 Rust Workspace

## Goal

Create the Rust workspace skeleton for Agentic Policy Kit.

This spec creates structure only. It does not implement policy logic.

## Files To Create Or Edit

- `Cargo.toml`
- `crates/agentic-policy/Cargo.toml`
- `crates/agentic-policy/src/lib.rs`
- `crates/agentic-guard/Cargo.toml`
- `crates/agentic-guard/src/main.rs`

## Required Workspace Shape

```text
Cargo.toml
crates/
  agentic-policy/
    Cargo.toml
    src/
      lib.rs
  agentic-guard/
    Cargo.toml
    src/
      main.rs
```

## Root Cargo.toml

Create a workspace with resolver version 2:

```toml
[workspace]
resolver = "2"
members = [
    "crates/agentic-policy",
    "crates/agentic-guard",
]
```

## agentic-policy Crate

Create a library crate named `agentic-policy`.

`crates/agentic-policy/src/lib.rs` must expose a simple public function so the
crate is testable:

```rust
pub fn crate_name() -> &'static str {
    "agentic-policy"
}
```

Add one unit test that asserts the function returns `agentic-policy`.

## agentic-guard Crate

Create a binary crate named `agentic-guard`.

The binary must depend on `agentic-policy` by path.

`crates/agentic-guard/src/main.rs` must print a short placeholder message:

```text
agentic-guard
```

No command-line parsing is required in this spec.

## Non-Goals

- Do not define task contract types.
- Do not define tool event types.
- Do not parse JSON.
- Do not implement policy evaluation.
- Do not add hook adapters.

## Acceptance Tests

- `cargo test --workspace` passes.
- `cargo run -p agentic-guard` prints `agentic-guard`.

## Manual Verification Command

```bash
cargo test --workspace
cargo run -p agentic-guard
```

