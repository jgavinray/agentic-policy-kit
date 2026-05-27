use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TaskContract {
    pub schema_version: u32,
    pub task_kind: TaskKind,
    pub canonical_paths: Vec<String>,
    pub allowed_mutations: Vec<MutationClass>,
    pub recovery: RecoveryPolicy,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RecoveryPolicy {
    pub allowed_next_actions: Vec<AllowedNextAction>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ToolEvent {
    pub phase: String,
    pub tool_name: String,
    pub tool_input: serde_json::Value,
    pub cwd: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PolicyDecision {
    pub decision: Decision,
    pub reason: DecisionReason,
    pub message: String,
    pub allowed_next_actions: Vec<AllowedNextAction>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskKind {
    ReadonlyCalibration,
    RecoveryOnly,
    ScopedImplementation,
    SourceUpdate,
    SkillUpdate,
    DependencyChange,
    SchemaChange,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MutationClass {
    ReadExistingFile,
    UpdateExistingFile,
    CreateNewFile,
    RunCommand,
    ValidationRun,
    CompletionClaim,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolIntent {
    ReadExistingFile,
    UpdateExistingFile,
    CreateNewFile,
    UnknownFileOperation,
    UnknownToolOperation,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AllowedNextAction {
    ReadCanonicalPath,
    StopAndReport,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Decision {
    Allow,
    Deny,
    Challenge,
    Terminate,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DecisionReason {
    AllowedByContract,
    PathDriftNearMatch,
    NewFileNotAllowed,
    MutationNotAllowed,
    MissingPathField,
    UnsupportedToolEvent,
    InvalidContract,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json;

    #[test]
    fn deserialize_task_contract() {
        let json = r#"{
            "schema_version": 1,
            "task_kind": "scoped_implementation",
            "canonical_paths": ["src/main.rs"],
            "allowed_mutations": ["update_existing_file"],
            "recovery": {
                "allowed_next_actions": ["read_canonical_path", "stop_and_report"]
            }
        }"#;
        let contract: TaskContract =
            serde_json::from_str(json).expect("failed to deserialize TaskContract");
        assert_eq!(contract.schema_version, 1);
        assert_eq!(contract.task_kind, TaskKind::ScopedImplementation);
        assert_eq!(contract.canonical_paths, vec!["src/main.rs"]);
    }

    #[test]
    fn deserialize_tool_event() {
        let json = r#"{
            "phase": "PreToolUse",
            "tool_name": "Write",
            "tool_input": {"path": "src/main.rs"},
            "cwd": "/project"
        }"#;
        let event: ToolEvent = serde_json::from_str(json).expect("failed to deserialize ToolEvent");
        assert_eq!(event.phase, "PreToolUse");
        assert_eq!(event.tool_name, "Write");
    }

    #[test]
    fn serialize_policy_decision() {
        let decision = PolicyDecision {
            decision: Decision::Deny,
            reason: DecisionReason::PathDriftNearMatch,
            message: "Attempted to create or edit a near-miss path for an existing requested file."
                .to_string(),
            allowed_next_actions: vec![
                AllowedNextAction::ReadCanonicalPath,
                AllowedNextAction::StopAndReport,
            ],
        };
        let json = serde_json::to_string(&decision).expect("failed to serialize PolicyDecision");
        assert!(json.contains("path_drift_near_match"));
        assert!(json.contains("deny"));
        assert!(json.contains("allowed_next_actions"));
    }

    #[test]
    fn enum_values_use_snake_case() {
        let json = r#"{
            "decision": "deny",
            "reason": "path_drift_near_match",
            "message": "test",
            "allowed_next_actions": ["read_canonical_path", "stop_and_report"]
        }"#;
        let d: PolicyDecision =
            serde_json::from_str(json).expect("failed to deserialize snake_case JSON");
        assert_eq!(d.decision, Decision::Deny);
        assert_eq!(d.reason, DecisionReason::PathDriftNearMatch);
        assert_eq!(
            d.allowed_next_actions,
            vec![
                AllowedNextAction::ReadCanonicalPath,
                AllowedNextAction::StopAndReport
            ]
        );
    }
}
