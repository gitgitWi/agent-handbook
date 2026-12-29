//! One module per `ap` subcommand. Each exposes `Args` and `run(&Args) -> anyhow::Result<u8>`.

pub mod commit_check;
pub mod doc_lint;
pub mod link;
pub mod mermaid_check;
pub mod spec_verify;
pub mod table_to_list;
pub mod test_inventory;
