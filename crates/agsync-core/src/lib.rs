//! agsync: applies MCP servers and skills from a remote git config repo
//! to the user-level configuration of coding agents.

// The core never touches the terminal: output goes through say::out! and say::err!.
#![deny(clippy::print_stdout, clippy::print_stderr)]
// std::env::set_var and remove_var are `unsafe` since edition 2024 because another thread may read
// the environment meanwhile. Only tests call them, with variable names of their own, so each of
// those calls carries no comment of its own.
#![cfg_attr(
    test,
    allow(
        clippy::undocumented_unsafe_blocks,
        reason = "tests change the environment; see the note above"
    )
)]

pub mod agent;
pub mod apply;
pub mod atomic;
pub mod background;
pub mod check;
pub mod checklog;
pub mod cleanup;
pub mod compose;
pub mod deliver;
pub mod desired;
pub mod doctor;
pub mod git;
pub mod hash;
pub mod history;
pub mod hook;
pub mod host;
pub mod import_cache;
pub mod init;
pub mod legacy;
pub mod lock;
pub mod machine;
pub mod manifest;
pub mod mcp;
pub mod mcp_commits;
pub mod mcp_run;
pub mod notify;
pub mod own;
pub mod panel;
pub mod paths;
pub mod pending;
pub mod plan;
pub mod plugin;
pub mod process;
pub mod prompt;
mod regular;
pub mod report;
pub mod resolved;
pub mod retention;
pub mod rollback;
pub mod say;
pub mod schedule;
pub mod secret;
pub mod self_update;
pub mod shell;
pub mod snapshot_cache;
pub mod source;
pub mod state;
pub mod tmp;
mod toml_error;
pub mod uninstall;
pub mod update;
pub mod validate;
pub mod watch;
pub mod which;
pub mod wrapper;
