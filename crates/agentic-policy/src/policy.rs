use crate::intent::classify_tool_intent;
use crate::path::{extract_target_path, is_near_match_path, normalize_target_path};
use crate::types::{
    AllowedNextAction, Decision, DecisionReason, MutationClass, PolicyDecision, TaskContract,
    ToolEvent, ToolIntent,
};

pub fn evaluate(contract: &TaskContract, event: &ToolEvent) -> PolicyDecision {
    if contract.schema_version != 1 {
        return deny(
            DecisionReason::InvalidContract,
            "Invalid task contract schema version.",
            vec![],
        );
    }

    let raw_path = match extract_target_path(event) {
        Ok(path) => path,
        Err(reason) => {
            return deny(
                reason,
                "Tool event does not include a supported path field.",
                vec![],
            );
        }
    };

    let normalized = match normalize_target_path(&event.cwd, &raw_path) {
        Ok(path) => path,
        Err(reason) => return deny(reason, "Tool event path is outside the workspace.", vec![]),
    };
    let intent = classify_tool_intent(event, &normalized);

    let exact_canonical_match = contract
        .canonical_paths
        .iter()
        .any(|canonical| normalize_contract_path(canonical) == normalized.relative);

    if is_mutation_intent(&intent)
        && !exact_canonical_match
        && contract.canonical_paths.iter().any(|canonical| {
            is_near_match_path(&normalized.relative, &normalize_contract_path(canonical))
        })
        && contract
            .allowed_mutations
            .contains(&MutationClass::UpdateExistingFile)
    {
        return deny(
            DecisionReason::PathDriftNearMatch,
            "Attempted to create or edit a near-miss path for an existing requested file.",
            vec![
                AllowedNextAction::ReadCanonicalPath,
                AllowedNextAction::StopAndReport,
            ],
        );
    }

    let Some(mutation) = mutation_for_intent(&intent) else {
        return deny(
            DecisionReason::UnsupportedToolEvent,
            "Unsupported tool event.",
            vec![],
        );
    };

    if exact_canonical_match && contract.allowed_mutations.contains(&mutation) {
        return PolicyDecision {
            decision: Decision::Allow,
            reason: DecisionReason::AllowedByContract,
            message: "Allowed by contract.".to_string(),
            allowed_next_actions: vec![],
        };
    }

    if mutation == MutationClass::CreateNewFile
        && !contract
            .allowed_mutations
            .contains(&MutationClass::CreateNewFile)
    {
        return deny(
            DecisionReason::NewFileNotAllowed,
            "Creating new files is not allowed by the task contract.",
            vec![],
        );
    }

    if !contract.allowed_mutations.contains(&mutation) {
        return deny(
            DecisionReason::MutationNotAllowed,
            "Mutation is not allowed by the task contract.",
            vec![],
        );
    }

    deny(
        DecisionReason::UnsupportedToolEvent,
        "Tool event is outside the task contract.",
        vec![],
    )
}

fn deny(
    reason: DecisionReason,
    message: impl Into<String>,
    allowed_next_actions: Vec<AllowedNextAction>,
) -> PolicyDecision {
    PolicyDecision {
        decision: Decision::Deny,
        reason,
        message: message.into(),
        allowed_next_actions,
    }
}

fn is_mutation_intent(intent: &ToolIntent) -> bool {
    matches!(
        intent,
        ToolIntent::UpdateExistingFile | ToolIntent::CreateNewFile
    )
}

fn mutation_for_intent(intent: &ToolIntent) -> Option<MutationClass> {
    match intent {
        ToolIntent::ReadExistingFile => Some(MutationClass::ReadExistingFile),
        ToolIntent::UpdateExistingFile => Some(MutationClass::UpdateExistingFile),
        ToolIntent::CreateNewFile => Some(MutationClass::CreateNewFile),
        ToolIntent::UnknownFileOperation | ToolIntent::UnknownToolOperation => None,
    }
}

fn normalize_contract_path(path: &str) -> String {
    path.replace('\\', "/")
        .trim_start_matches("./")
        .trim_start_matches('/')
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{RecoveryPolicy, TaskKind};
    use serde_json::json;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_workspace() -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after UNIX epoch")
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "agentic-policy-policy-{}-{nanos}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).expect("failed to create temp workspace");
        dir
    }

    fn contract() -> TaskContract {
        TaskContract {
            schema_version: 1,
            task_kind: TaskKind::SourceUpdate,
            canonical_paths: vec!["orchestrator/src/context_ledger.rs".to_string()],
            allowed_mutations: vec![MutationClass::UpdateExistingFile],
            recovery: RecoveryPolicy {
                allowed_next_actions: vec![
                    AllowedNextAction::ReadCanonicalPath,
                    AllowedNextAction::StopAndReport,
                ],
            },
        }
    }

    fn event(cwd: &str, tool_name: &str, tool_input: serde_json::Value) -> ToolEvent {
        ToolEvent {
            phase: "pre_tool_use".to_string(),
            tool_name: tool_name.to_string(),
            tool_input,
            cwd: cwd.to_string(),
        }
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

    fn load_contract_fixture() -> TaskContract {
        let path = fixture_path(&["fixtures", "contracts", "source-update-context-ledger.json"]);
        let json = fs::read_to_string(path).expect("failed to read contract fixture");
        serde_json::from_str(&json).expect("failed to parse contract fixture")
    }

    fn load_tool_event_fixture(case_name: &str, workspace: &Path) -> ToolEvent {
        let path = fixture_path(&["fixtures", "path-drift", case_name, "tool-event.json"]);
        let json = fs::read_to_string(path)
            .expect("failed to read tool-event fixture")
            .replace(
                "__WORKSPACE__",
                workspace.to_str().expect("workspace should be UTF-8"),
            );
        serde_json::from_str(&json).expect("failed to parse tool-event fixture")
    }

    fn load_expected_decision_fixture(case_name: &str) -> serde_json::Value {
        let path = fixture_path(&[
            "fixtures",
            "path-drift",
            case_name,
            "expected-decision.json",
        ]);
        let json = fs::read_to_string(path).expect("failed to read expected decision fixture");
        serde_json::from_str(&json).expect("failed to parse expected decision fixture")
    }

    #[test]
    fn policy_allows_exact_canonical_write_to_existing_file() {
        let workspace = temp_workspace();
        create_canonical_file(&workspace);

        let decision = evaluate(
            &contract(),
            &event(
                workspace.to_str().expect("workspace should be UTF-8"),
                "Write",
                json!({"file_path": "orchestrator/src/context_ledger.rs"}),
            ),
        );

        assert_eq!(decision.decision, Decision::Allow);
        assert_eq!(decision.reason, DecisionReason::AllowedByContract);

        fs::remove_dir_all(workspace).expect("failed to clean temp workspace");
    }

    #[test]
    fn policy_denies_write_to_context_leder_near_match() {
        let workspace = temp_workspace();
        create_canonical_file(&workspace);

        let decision = evaluate(
            &contract(),
            &event(
                workspace.to_str().expect("workspace should be UTF-8"),
                "Write",
                json!({"file_path": "orchestrator/src/context_leder.rs"}),
            ),
        );

        assert_eq!(decision.decision, Decision::Deny);
        assert_eq!(decision.reason, DecisionReason::PathDriftNearMatch);
        assert_eq!(
            decision.message,
            "Attempted to create or edit a near-miss path for an existing requested file."
        );
        assert_eq!(
            decision.allowed_next_actions,
            vec![
                AllowedNextAction::ReadCanonicalPath,
                AllowedNextAction::StopAndReport,
            ]
        );

        fs::remove_dir_all(workspace).expect("failed to clean temp workspace");
    }

    #[test]
    fn policy_denies_new_unrelated_file_when_create_is_not_allowed() {
        let workspace = temp_workspace();
        create_canonical_file(&workspace);

        let decision = evaluate(
            &contract(),
            &event(
                workspace.to_str().expect("workspace should be UTF-8"),
                "Write",
                json!({"file_path": "orchestrator/src/unrelated.rs"}),
            ),
        );

        assert_eq!(decision.decision, Decision::Deny);
        assert_eq!(decision.reason, DecisionReason::NewFileNotAllowed);

        fs::remove_dir_all(workspace).expect("failed to clean temp workspace");
    }

    #[test]
    fn policy_denies_missing_path_field() {
        let workspace = temp_workspace();

        let decision = evaluate(
            &contract(),
            &event(
                workspace.to_str().expect("workspace should be UTF-8"),
                "Write",
                json!({"content": "hello"}),
            ),
        );

        assert_eq!(decision.decision, Decision::Deny);
        assert_eq!(decision.reason, DecisionReason::MissingPathField);

        fs::remove_dir_all(workspace).expect("failed to clean temp workspace");
    }

    #[test]
    fn policy_denies_unsupported_tool() {
        let workspace = temp_workspace();
        create_canonical_file(&workspace);

        let decision = evaluate(
            &contract(),
            &event(
                workspace.to_str().expect("workspace should be UTF-8"),
                "Bash",
                json!({"file_path": "orchestrator/src/context_ledger.rs"}),
            ),
        );

        assert_eq!(decision.decision, Decision::Deny);
        assert_eq!(decision.reason, DecisionReason::UnsupportedToolEvent);

        fs::remove_dir_all(workspace).expect("failed to clean temp workspace");
    }

    #[test]
    fn fixture_path_drift_decisions_match_expected_json() {
        let cases = [
            "allow-canonical-write",
            "deny-context-leder",
            "deny-new-file",
            "deny-missing-path-field",
        ];

        for case_name in cases {
            let workspace = temp_workspace();
            create_canonical_file(&workspace);

            let contract = load_contract_fixture();
            let event = load_tool_event_fixture(case_name, &workspace);
            let expected = load_expected_decision_fixture(case_name);
            let actual = serde_json::to_value(evaluate(&contract, &event))
                .expect("failed to serialize policy decision");

            assert_eq!(actual, expected, "fixture case {case_name} did not match");

            fs::remove_dir_all(workspace).expect("failed to clean temp workspace");
        }
    }
}
