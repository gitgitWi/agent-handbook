//! `ap` (agent-playbook): one binary for the handbook's executable contracts.

pub mod commands;
mod markdown;
mod util;

use std::process::ExitCode;

use clap::{Parser, Subcommand};

/// Exit codes shared by every subcommand.
pub mod exit {
    pub const OK: u8 = 0;
    pub const FINDINGS: u8 = 1;
    pub const USAGE: u8 = 2;
    pub const MISSING_TOOL: u8 = 3;
}

#[derive(Debug, Parser)]
#[command(
    name = "ap",
    version,
    about = "agent-playbook CLI: handbook lint, commit, test, Mermaid, TLA+, and skill-link tools",
    propagate_version = true
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Lint Markdown for tables, model version pins, legacy duplicates, and leak patterns.
    DocLint(commands::doc_lint::Args),
    /// Rewrite Markdown tables with 2+ columns as nested bullet lists.
    TableToList(commands::table_to_list::Args),
    /// Check commit messages against the Conventional Commit contract.
    CommitCheck(commands::commit_check::Args),
    /// List every test in a repository at a git ref.
    TestInventory(commands::test_inventory::Args),
    /// Render-check Mermaid blocks with the official Mermaid CLI.
    MermaidCheck(commands::mermaid_check::Args),
    /// Run TLC configurations and Lean builds against expected.json baselines.
    SpecVerify(commands::spec_verify::Args),
    /// Link handbook skills into agent harnesses and repositories.
    Link(commands::link::Args),
}

/// Parse `std::env::args` and run the selected subcommand.
pub fn run() -> ExitCode {
    let cli = Cli::parse();
    let result = match cli.command {
        Command::DocLint(args) => commands::doc_lint::run(&args),
        Command::TableToList(args) => commands::table_to_list::run(&args),
        Command::CommitCheck(args) => commands::commit_check::run(&args),
        Command::TestInventory(args) => commands::test_inventory::run(&args),
        Command::MermaidCheck(args) => commands::mermaid_check::run(&args),
        Command::SpecVerify(args) => commands::spec_verify::run(&args),
        Command::Link(args) => commands::link::run(&args),
    };
    match result {
        Ok(code) => ExitCode::from(code),
        Err(err) => {
            eprintln!("error: {err:#}");
            ExitCode::from(exit::USAGE)
        }
    }
}
