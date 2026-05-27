use crate::path::NormalizedPath;
use crate::types::{ToolEvent, ToolIntent};

pub fn classify_tool_intent(event: &ToolEvent, normalized: &NormalizedPath) -> ToolIntent {
    let target_exists = normalized.absolute.exists();

    match event.tool_name.as_str() {
        "Read" if target_exists => ToolIntent::ReadExistingFile,
        "Read" => ToolIntent::UnknownFileOperation,
        "Edit" | "MultiEdit" if target_exists => ToolIntent::UpdateExistingFile,
        "Edit" | "MultiEdit" => ToolIntent::UnknownFileOperation,
        "Write" if target_exists => ToolIntent::UpdateExistingFile,
        "Write" => ToolIntent::CreateNewFile,
        _ => ToolIntent::UnknownToolOperation,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn make_event(tool_name: &str) -> ToolEvent {
        ToolEvent {
            phase: "pre_tool_use".to_string(),
            tool_name: tool_name.to_string(),
            tool_input: json!({"file_path": "target.rs"}),
            cwd: "/tmp".to_string(),
        }
    }

    fn temp_workspace() -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after UNIX epoch")
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "agentic-policy-intent-{}-{nanos}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).expect("failed to create temp workspace");
        dir
    }

    #[test]
    fn intent_classification_matches_tool_and_target_existence() {
        let workspace = temp_workspace();
        let existing = workspace.join("target.rs");
        fs::write(&existing, "fn main() {}\n").expect("failed to write temp file");
        let missing = workspace.join("missing.rs");

        let cases = [
            ("Read", &existing, ToolIntent::ReadExistingFile),
            ("Read", &missing, ToolIntent::UnknownFileOperation),
            ("Edit", &existing, ToolIntent::UpdateExistingFile),
            ("Edit", &missing, ToolIntent::UnknownFileOperation),
            ("MultiEdit", &existing, ToolIntent::UpdateExistingFile),
            ("MultiEdit", &missing, ToolIntent::UnknownFileOperation),
            ("Write", &existing, ToolIntent::UpdateExistingFile),
            ("Write", &missing, ToolIntent::CreateNewFile),
            ("Bash", &existing, ToolIntent::UnknownToolOperation),
            ("Bash", &missing, ToolIntent::UnknownToolOperation),
        ];

        for (tool_name, absolute, expected) in cases {
            let event = make_event(tool_name);
            let normalized = NormalizedPath {
                absolute: absolute.to_path_buf(),
                relative: absolute
                    .file_name()
                    .expect("test path should have file name")
                    .to_string_lossy()
                    .to_string(),
            };

            assert_eq!(classify_tool_intent(&event, &normalized), expected);
        }

        fs::remove_dir_all(workspace).expect("failed to clean temp workspace");
    }

    #[test]
    fn tool_intent_serializes_as_snake_case() {
        let json = serde_json::to_string(&ToolIntent::UnknownFileOperation)
            .expect("failed to serialize ToolIntent");
        assert_eq!(json, "\"unknown_file_operation\"");
    }
}
