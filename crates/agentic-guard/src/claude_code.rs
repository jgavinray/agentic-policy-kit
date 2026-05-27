use agentic_policy::{evaluate, Decision, PolicyDecision, TaskContract, ToolEvent};
use anyhow::{Context, Result};
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Debug, Deserialize)]
struct ClaudeCodePreToolUseInput {
    hook_event_name: Option<String>,
    tool_name: String,
    tool_input: Value,
    cwd: Option<String>,
}

pub fn evaluate_pre_tool_use_json(contract: &TaskContract, input_json: &str) -> Result<Value> {
    let input: ClaudeCodePreToolUseInput = serde_json::from_str(input_json)
        .context("failed to parse Claude Code PreToolUse JSON from stdin")?;
    let cwd = match input.cwd {
        Some(cwd) => cwd,
        None => std::env::current_dir()
            .context("failed to read current working directory")?
            .to_string_lossy()
            .to_string(),
    };

    let event = ToolEvent {
        phase: input
            .hook_event_name
            .unwrap_or_else(|| "PreToolUse".to_string()),
        tool_name: input.tool_name,
        tool_input: input.tool_input,
        cwd,
    };
    let decision = evaluate(contract, &event);

    Ok(map_pre_tool_use_output(&decision))
}

fn map_pre_tool_use_output(decision: &PolicyDecision) -> Value {
    if decision.decision == Decision::Allow {
        return json!({});
    }

    let reason = serde_json::to_value(&decision.reason)
        .ok()
        .and_then(|value| value.as_str().map(str::to_string))
        .unwrap_or_else(|| "unsupported_tool_event".to_string());

    json!({
        "hookSpecificOutput": {
            "hookEventName": "PreToolUse",
            "permissionDecision": "deny",
            "permissionDecisionReason": format!("{reason}: {}", decision.message),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_workspace() -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after UNIX epoch")
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "agentic-guard-claude-code-{}-{nanos}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).expect("failed to create temp workspace");
        dir
    }

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .expect("failed to resolve repository root")
    }

    fn fixture_path(parts: &[&str]) -> PathBuf {
        let mut path = repo_root();
        for part in parts {
            path.push(part);
        }
        path
    }

    fn create_canonical_file(workspace: &Path) {
        let canonical = workspace.join("orchestrator/src/context_ledger.rs");
        fs::create_dir_all(
            canonical
                .parent()
                .expect("canonical path should have parent"),
        )
        .expect("failed to create canonical parent");
        fs::write(canonical, "pub fn context_ledger() {}\n")
            .expect("failed to write canonical file");
    }

    fn load_contract_fixture() -> TaskContract {
        let path = fixture_path(&["fixtures", "contracts", "source-update-context-ledger.json"]);
        let json = fs::read_to_string(path).expect("failed to read contract fixture");
        serde_json::from_str(&json).expect("failed to parse contract fixture")
    }

    #[test]
    fn claude_code_denial_fixture_emits_expected_json() {
        let workspace = temp_workspace();
        create_canonical_file(&workspace);

        let contract = load_contract_fixture();
        let input_path = fixture_path(&[
            "fixtures",
            "claude-code",
            "deny-context-leder-pre-tool-use.json",
        ]);
        let expected_path = fixture_path(&[
            "fixtures",
            "claude-code",
            "expected-deny-context-leder-output.json",
        ]);
        let input = fs::read_to_string(input_path)
            .expect("failed to read Claude Code input fixture")
            .replace(
                "__WORKSPACE__",
                workspace.to_str().expect("workspace should be UTF-8"),
            );
        let expected: Value = serde_json::from_str(
            &fs::read_to_string(expected_path).expect("failed to read expected output fixture"),
        )
        .expect("failed to parse expected output fixture");

        let actual = evaluate_pre_tool_use_json(&contract, &input)
            .expect("adapter should evaluate policy deny successfully");

        assert_eq!(actual, expected);

        fs::remove_dir_all(workspace).expect("failed to clean temp workspace");
    }

    #[test]
    fn claude_code_invalid_stdin_json_errors() {
        let contract = load_contract_fixture();

        assert!(evaluate_pre_tool_use_json(&contract, "{bad json").is_err());
    }
}
