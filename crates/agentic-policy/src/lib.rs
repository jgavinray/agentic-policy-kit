pub mod intent;
pub mod path;
pub mod policy;
pub mod types;

pub use intent::classify_tool_intent;
pub use path::{extract_target_path, is_near_match_path, normalize_target_path, NormalizedPath};
pub use policy::evaluate;
pub use types::{
    AllowedNextAction, Decision, DecisionReason, MutationClass, PolicyDecision, RecoveryPolicy,
    TaskContract, TaskKind, ToolEvent, ToolIntent,
};

pub fn crate_name() -> &'static str {
    "agentic-policy"
}

#[cfg(test)]
mod tests {
    use super::crate_name;

    #[test]
    fn test_returns_name() {
        assert_eq!(crate_name(), "agentic-policy");
    }
}
