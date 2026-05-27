use std::path::PathBuf;

use serde_json::Value;

use super::types::{DecisionReason, ToolEvent};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NormalizedPath {
    pub absolute: PathBuf,
    pub relative: String,
}

pub fn extract_target_path(event: &ToolEvent) -> Result<String, DecisionReason> {
    let fields = ["file_path", "path", "filename"];
    for &field in &fields {
        if let Some(Value::String(s)) = event.tool_input.get(field) {
            let trimmed = s.trim();
            if !trimmed.is_empty() {
                return Ok(trimmed.to_string());
            }
        }
    }
    Err(DecisionReason::MissingPathField)
}

pub fn normalize_target_path(cwd: &str, raw_path: &str) -> Result<NormalizedPath, DecisionReason> {
    let relative_parts = if raw_path.starts_with('/') {
        let cwd_parts = normalize_absolute_parts(cwd)?;
        let raw_parts = normalize_absolute_parts(raw_path)?;

        if raw_parts.len() < cwd_parts.len() || raw_parts[..cwd_parts.len()] != cwd_parts {
            return Err(DecisionReason::UnsupportedToolEvent);
        }

        raw_parts[cwd_parts.len()..].to_vec()
    } else {
        normalize_relative_parts(raw_path)?
    };

    let relative = relative_parts.join("/");
    let mut absolute = PathBuf::from(cwd);
    for part in &relative_parts {
        absolute.push(part);
    }

    Ok(NormalizedPath { absolute, relative })
}

pub fn is_near_match_path(proposed_relative: &str, canonical_relative: &str) -> bool {
    let proposed = proposed_relative.replace('\\', "/");
    let canonical = canonical_relative.replace('\\', "/");
    let Some((proposed_parent, proposed_file)) = split_parent_and_file(&proposed) else {
        return false;
    };
    let Some((canonical_parent, canonical_file)) = split_parent_and_file(&canonical) else {
        return false;
    };

    if proposed_parent != canonical_parent || proposed_file == canonical_file {
        return false;
    }

    matches!(edit_distance(proposed_file, canonical_file), 1 | 2)
}

fn normalize_absolute_parts(path: &str) -> Result<Vec<String>, DecisionReason> {
    normalize_parts(path.trim_start_matches('/'))
}

fn normalize_relative_parts(path: &str) -> Result<Vec<String>, DecisionReason> {
    normalize_parts(path)
}

fn normalize_parts(path: &str) -> Result<Vec<String>, DecisionReason> {
    let mut parts = Vec::new();

    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                if parts.pop().is_none() {
                    return Err(DecisionReason::UnsupportedToolEvent);
                }
            }
            _ => parts.push(part.to_string()),
        }
    }

    Ok(parts)
}

fn split_parent_and_file(path: &str) -> Option<(&str, &str)> {
    let trimmed = path.trim_matches('/');
    if trimmed.is_empty() {
        return None;
    }

    match trimmed.rsplit_once('/') {
        Some((parent, file)) if !file.is_empty() => Some((parent, file)),
        Some(_) => None,
        None => Some(("", trimmed)),
    }
}

fn edit_distance(left: &str, right: &str) -> usize {
    let left_chars: Vec<char> = left.chars().collect();
    let right_chars: Vec<char> = right.chars().collect();
    let mut previous: Vec<usize> = (0..=right_chars.len()).collect();
    let mut current = vec![0; right_chars.len() + 1];

    for (left_index, left_char) in left_chars.iter().enumerate() {
        current[0] = left_index + 1;
        for (right_index, right_char) in right_chars.iter().enumerate() {
            let deletion = previous[right_index + 1] + 1;
            let insertion = current[right_index] + 1;
            let substitution = previous[right_index] + usize::from(left_char != right_char);
            current[right_index + 1] = deletion.min(insertion).min(substitution);
        }
        previous.clone_from(&current);
    }

    previous[right_chars.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_event(tool_input: Value) -> ToolEvent {
        ToolEvent {
            phase: "PreToolUse".to_string(),
            tool_name: "Test".to_string(),
            tool_input,
            cwd: "/project".to_string(),
        }
    }

    #[test]
    fn extracts_target_path_from_supported_fields() {
        let cases = [
            (serde_json::json!({"file_path": "src/lib.rs"}), "src/lib.rs"),
            (serde_json::json!({"path": "README.md"}), "README.md"),
            (serde_json::json!({"filename": "Cargo.toml"}), "Cargo.toml"),
            (
                serde_json::json!({"file_path": "  src/main.rs  "}),
                "src/main.rs",
            ),
        ];

        for (tool_input, expected) in cases {
            let event = make_event(tool_input);
            assert_eq!(extract_target_path(&event).unwrap(), expected);
        }
    }

    #[test]
    fn extraction_prefers_first_non_empty_supported_field() {
        let event = make_event(serde_json::json!({
            "file_path": "",
            "path": "fallback.rs",
            "filename": "ignored.rs"
        }));

        assert_eq!(extract_target_path(&event).unwrap(), "fallback.rs");
    }

    #[test]
    fn extraction_skips_non_string_values() {
        let event = make_event(serde_json::json!({
            "file_path": 42,
            "path": "fallback.rs"
        }));

        assert_eq!(extract_target_path(&event).unwrap(), "fallback.rs");
    }

    #[test]
    fn extraction_returns_missing_path_field_when_no_path_is_found() {
        let event = make_event(serde_json::json!({"command": "cargo test"}));

        assert_eq!(
            extract_target_path(&event).unwrap_err(),
            DecisionReason::MissingPathField
        );
    }

    #[test]
    fn normalizes_paths_relative_to_cwd() {
        let cases = [
            ("/repo", "src/lib.rs", "src/lib.rs", "/repo/src/lib.rs"),
            (
                "/repo",
                "/repo/src/lib.rs",
                "src/lib.rs",
                "/repo/src/lib.rs",
            ),
            ("/repo", "./src/lib.rs", "src/lib.rs", "/repo/src/lib.rs"),
            ("/repo", "src/../README.md", "README.md", "/repo/README.md"),
        ];

        for (cwd, raw_path, expected_relative, expected_absolute) in cases {
            let normalized = normalize_target_path(cwd, raw_path).unwrap();
            assert_eq!(normalized.relative, expected_relative);
            assert_eq!(normalized.absolute, PathBuf::from(expected_absolute));
        }
    }

    #[test]
    fn normalization_rejects_paths_that_escape_cwd() {
        let cases = ["../outside.rs", "/tmp/outside.rs"];

        for raw_path in cases {
            assert_eq!(
                normalize_target_path("/repo", raw_path).unwrap_err(),
                DecisionReason::UnsupportedToolEvent
            );
        }
    }

    #[test]
    fn detects_conservative_near_match_paths() {
        let cases = [
            (
                "orchestrator/src/context_leder.rs",
                "orchestrator/src/context_ledger.rs",
                true,
            ),
            (
                "orchestrator/src/context_ledler.rs",
                "orchestrator/src/context_ledger.rs",
                true,
            ),
            (
                "orchestrator/src/context_ledger.rs",
                "orchestrator/src/context_ledger.rs",
                false,
            ),
            (
                "orchestrator/src/README.md",
                "orchestrator/src/context_ledger.rs",
                false,
            ),
            (
                "tests/context_leder.rs",
                "orchestrator/src/context_ledger.rs",
                false,
            ),
            (
                "orchestrator\\src\\context_leder.rs",
                "orchestrator/src/context_ledger.rs",
                true,
            ),
        ];

        for (proposed, canonical, expected) in cases {
            assert_eq!(is_near_match_path(proposed, canonical), expected);
        }
    }

    #[test]
    fn near_match_uses_local_edit_distance() {
        assert_eq!(edit_distance("abc", "abc"), 0);
        assert_eq!(edit_distance("abc", "ab"), 1);
        assert_eq!(edit_distance("abc", "adc"), 1);
        assert_eq!(edit_distance("abc", "axdc"), 2);
        assert_eq!(edit_distance("abc", "xyz"), 3);
    }
}
