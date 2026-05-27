mod claude_code;

use agentic_policy::{evaluate, TaskContract, ToolEvent};
use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

#[derive(Parser)]
#[command(name = "agentic-guard", about = "Agentic Policy Kit guardrail")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Evaluate a tool event against a task contract
    Evaluate {
        /// Path to task contract JSON file
        #[arg(short = 'c', long)]
        contract: PathBuf,
    },
    /// Run a host hook adapter
    Hook {
        #[command(subcommand)]
        command: HookCommand,
    },
}

#[derive(Subcommand)]
enum HookCommand {
    /// Claude Code hook adapters
    #[command(name = "claude-code")]
    ClaudeCode {
        #[command(subcommand)]
        command: ClaudeCodeCommand,
    },
}

#[derive(Subcommand)]
enum ClaudeCodeCommand {
    /// Evaluate a Claude Code PreToolUse hook event
    #[command(name = "pre-tool-use")]
    PreToolUse {
        /// Path to task contract JSON file
        #[arg(short = 'c', long)]
        contract: PathBuf,
    },
}

fn read_stdin() -> Result<String> {
    let mut buf = String::new();
    io::stdin()
        .read_to_string(&mut buf)
        .context("failed to read stdin")?;
    Ok(buf)
}

fn read_contract(path: &Path) -> Result<TaskContract> {
    let contract_bytes = std::fs::read(path).context("failed to read contract file")?;
    serde_json::from_slice(&contract_bytes).context("failed to parse contract JSON")
}

fn run() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Evaluate { contract } => {
            let contract = read_contract(&contract)?;
            let stdin = read_stdin()?;
            let event: ToolEvent = serde_json::from_str(&stdin)
                .context("failed to parse ToolEvent JSON from stdin")?;

            let decision = evaluate(&contract, &event);
            let json = serde_json::to_string(&decision)?;
            println!("{}", json);
        }
        Command::Hook {
            command:
                HookCommand::ClaudeCode {
                    command: ClaudeCodeCommand::PreToolUse { contract },
                },
        } => {
            let contract = read_contract(&contract)?;
            let stdin = read_stdin()?;
            let output = claude_code::evaluate_pre_tool_use_json(&contract, &stdin)?;
            let json = serde_json::to_string(&output)?;
            println!("{}", json);
        }
    }

    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}
