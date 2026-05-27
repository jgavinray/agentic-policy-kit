#!/usr/bin/env bash
set -euo pipefail

usage() {
  cat <<'USAGE'
Install Agentic Policy Kit as a Claude Code PreToolUse hook.

Usage:
  scripts/install-claude-code-hook.sh --project /path/to/project [options]

Required:
  --project PATH            Project/repo to protect with the Claude Code hook.

Options:
  --contract PATH           Source task contract JSON to copy into the project.
                            Defaults to fixtures/contracts/source-update-context-ledger.json.
  --contract-dest PATH      Destination contract path.
                            Defaults to <project>/.agentic-policy/task-contract.json.
  --install-bin PATH        Stable binary install path.
                            Defaults to $HOME/.local/bin/agentic-guard.
  --settings local|project  Write .claude/settings.local.json or .claude/settings.json.
                            Defaults to local.
  --matcher PATTERN         Claude Code tool matcher. Defaults to Write|Edit|MultiEdit.
  --timeout SECONDS         Hook timeout in seconds. Defaults to 5.
  --force-contract          Overwrite an existing destination task contract.
  --no-build                Skip cargo build and install the existing release binary.
  --dry-run                 Print planned paths and exit without writing.
  -h, --help                Show this help.

Example:
  scripts/install-claude-code-hook.sh --project ~/dev/agentic-os

After install, Claude Code will run:
  agentic-guard hook claude-code pre-tool-use --contract <project>/.agentic-policy/task-contract.json

The hook receives Claude Code JSON on stdin and returns a structured deny
decision when path drift is detected.
USAGE
}

die() {
  printf 'error: %s\n' "$*" >&2
  exit 1
}

info() {
  printf '%s\n' "$*"
}

abs_path() {
  local path="$1"
  if [[ -d "$path" ]]; then
    (cd "$path" && pwd -P)
  else
    local dir
    dir="$(dirname "$path")"
    local base
    base="$(basename "$path")"
    (cd "$dir" && printf '%s/%s\n' "$(pwd -P)" "$base")
  fi
}

abs_file_path() {
  local path="$1"
  if [[ "$path" == /* ]]; then
    printf '%s\n' "$path"
  else
    printf '%s/%s\n' "$(pwd -P)" "$path"
  fi
}

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
POLICY_KIT_DIR="$(cd "$SCRIPT_DIR/.." && pwd -P)"

PROJECT_DIR=""
CONTRACT_SRC="$POLICY_KIT_DIR/fixtures/contracts/source-update-context-ledger.json"
CONTRACT_DEST=""
INSTALL_BIN="${HOME:-}/.local/bin/agentic-guard"
SETTINGS_SCOPE="local"
MATCHER="Write|Edit|MultiEdit"
TIMEOUT_SECONDS="5"
FORCE_CONTRACT="false"
BUILD_RELEASE="true"
DRY_RUN="false"

while [[ $# -gt 0 ]]; do
  case "$1" in
    --project)
      PROJECT_DIR="${2:-}"
      shift 2
      ;;
    --contract)
      CONTRACT_SRC="${2:-}"
      shift 2
      ;;
    --contract-dest)
      CONTRACT_DEST="${2:-}"
      shift 2
      ;;
    --install-bin)
      INSTALL_BIN="${2:-}"
      shift 2
      ;;
    --settings)
      SETTINGS_SCOPE="${2:-}"
      shift 2
      ;;
    --matcher)
      MATCHER="${2:-}"
      shift 2
      ;;
    --timeout)
      TIMEOUT_SECONDS="${2:-}"
      shift 2
      ;;
    --force-contract)
      FORCE_CONTRACT="true"
      shift
      ;;
    --no-build)
      BUILD_RELEASE="false"
      shift
      ;;
    --dry-run)
      DRY_RUN="true"
      shift
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      die "unknown argument: $1"
      ;;
  esac
done

[[ -n "$PROJECT_DIR" ]] || die "--project is required"
[[ "$SETTINGS_SCOPE" == "local" || "$SETTINGS_SCOPE" == "project" ]] || die "--settings must be local or project"
[[ "$TIMEOUT_SECONDS" =~ ^[0-9]+$ ]] || die "--timeout must be an integer number of seconds"
[[ -n "${HOME:-}" ]] || die "HOME is not set; pass --install-bin explicitly"

PROJECT_DIR="$(abs_path "$PROJECT_DIR")"
CONTRACT_SRC="$(abs_path "$CONTRACT_SRC")"
INSTALL_BIN="$(abs_file_path "$INSTALL_BIN")"

[[ -d "$PROJECT_DIR" ]] || die "project directory does not exist: $PROJECT_DIR"
[[ -f "$CONTRACT_SRC" ]] || die "contract source does not exist: $CONTRACT_SRC"

if [[ -z "$CONTRACT_DEST" ]]; then
  CONTRACT_DEST="$PROJECT_DIR/.agentic-policy/task-contract.json"
else
  CONTRACT_DEST="$(abs_file_path "$CONTRACT_DEST")"
fi

if [[ "$SETTINGS_SCOPE" == "local" ]]; then
  SETTINGS_PATH="$PROJECT_DIR/.claude/settings.local.json"
else
  SETTINGS_PATH="$PROJECT_DIR/.claude/settings.json"
fi

RELEASE_BIN="$POLICY_KIT_DIR/target/release/agentic-guard"

info "Agentic Policy Kit install plan"
info "  policy kit:     $POLICY_KIT_DIR"
info "  project:        $PROJECT_DIR"
info "  binary:         $INSTALL_BIN"
info "  contract src:   $CONTRACT_SRC"
info "  contract dest:  $CONTRACT_DEST"
info "  settings:       $SETTINGS_PATH"
info "  matcher:        $MATCHER"
info "  timeout:        ${TIMEOUT_SECONDS}s"
info ""

if [[ "$DRY_RUN" == "true" ]]; then
  info "dry-run only; no files changed"
  exit 0
fi

command -v python3 >/dev/null 2>&1 || die "python3 is required to merge Claude Code settings JSON"

if [[ "$BUILD_RELEASE" == "true" ]]; then
  command -v cargo >/dev/null 2>&1 || die "cargo is required"
  info "Building release binary..."
  (cd "$POLICY_KIT_DIR" && cargo build --release -p agentic-guard)
fi

[[ -x "$RELEASE_BIN" ]] || die "release binary not found; run without --no-build or build manually: $RELEASE_BIN"

info "Installing binary..."
mkdir -p "$(dirname "$INSTALL_BIN")"
install -m 0755 "$RELEASE_BIN" "$INSTALL_BIN"

info "Installing task contract..."
mkdir -p "$(dirname "$CONTRACT_DEST")"
if [[ -f "$CONTRACT_DEST" && "$FORCE_CONTRACT" != "true" ]]; then
  info "  keeping existing contract: $CONTRACT_DEST"
else
  cp "$CONTRACT_SRC" "$CONTRACT_DEST"
fi

info "Merging Claude Code hook settings..."
mkdir -p "$(dirname "$SETTINGS_PATH")"

python3 - "$SETTINGS_PATH" "$INSTALL_BIN" "$CONTRACT_DEST" "$MATCHER" "$TIMEOUT_SECONDS" <<'PY'
import json
import sys
from pathlib import Path

settings_path = Path(sys.argv[1])
binary_path = sys.argv[2]
contract_path = sys.argv[3]
matcher = sys.argv[4]
timeout_seconds = int(sys.argv[5])

if settings_path.exists():
    try:
        settings = json.loads(settings_path.read_text())
    except json.JSONDecodeError as exc:
        raise SystemExit(f"invalid JSON in {settings_path}: {exc}") from exc
else:
    settings = {}

if not isinstance(settings, dict):
    raise SystemExit(f"{settings_path} must contain a JSON object")

hook = {
    "type": "command",
    "command": binary_path,
    "args": [
        "hook",
        "claude-code",
        "pre-tool-use",
        "--contract",
        contract_path,
    ],
    "timeout": timeout_seconds,
    "statusMessage": "Agentic Policy Kit checking tool path",
}

hooks = settings.setdefault("hooks", {})
if not isinstance(hooks, dict):
    raise SystemExit(f"{settings_path}: hooks must be a JSON object")

pre_tool_use = hooks.setdefault("PreToolUse", [])
if not isinstance(pre_tool_use, list):
    raise SystemExit(f"{settings_path}: hooks.PreToolUse must be a JSON array")

for group in pre_tool_use:
    if not isinstance(group, dict):
        continue
    group_hooks = group.get("hooks")
    if not isinstance(group_hooks, list):
        continue
    for existing_hook in group_hooks:
        if (
            isinstance(existing_hook, dict)
            and existing_hook.get("type") == hook["type"]
            and existing_hook.get("command") == hook["command"]
            and existing_hook.get("args") == hook["args"]
        ):
            existing_hook.update(hook)
            break
    else:
        continue
    break
else:
    target_group = None
    for group in pre_tool_use:
        if isinstance(group, dict) and group.get("matcher") == matcher:
            target_group = group
            break

    if target_group is None:
        pre_tool_use.append({"matcher": matcher, "hooks": [hook]})
    else:
        group_hooks = target_group.setdefault("hooks", [])
        if not isinstance(group_hooks, list):
            raise SystemExit(f"{settings_path}: matcher group hooks must be a JSON array")
        group_hooks.append(hook)

settings_path.write_text(json.dumps(settings, indent=2, sort_keys=False) + "\n")
PY

if [[ "$SETTINGS_SCOPE" == "local" && -d "$PROJECT_DIR/.git" ]]; then
  EXCLUDE_PATH="$PROJECT_DIR/.git/info/exclude"
  mkdir -p "$(dirname "$EXCLUDE_PATH")"
  touch "$EXCLUDE_PATH"
  if ! grep -qxF ".claude/settings.local.json" "$EXCLUDE_PATH"; then
    printf '\n# Local Claude Code hook settings\n.claude/settings.local.json\n' >> "$EXCLUDE_PATH"
  fi
fi

info ""
info "Installed."
info "Verify with:"
info "  $INSTALL_BIN hook claude-code pre-tool-use --contract $CONTRACT_DEST < $POLICY_KIT_DIR/fixtures/claude-code/deny-context-leder-pre-tool-use.json"
info ""
info "Next: edit $CONTRACT_DEST so canonical_paths and allowed_mutations match the task you want Claude Code to perform."
