//! agsync command line.

// Same list as `[workspace.lints.clippy]` in Cargo.toml; see the note there.
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::todo,
    clippy::unimplemented,
    clippy::indexing_slicing,
    clippy::cognitive_complexity,
    clippy::too_many_lines,
    clippy::too_many_arguments,
    clippy::undocumented_unsafe_blocks,
    clippy::dbg_macro
)]

use agsync_core::say::Stream;
use clap::{Parser, Subcommand};
use prompt::from_flag;

mod apply;
mod cmd;
mod init;
mod prompt;
mod report;
mod rollback;

/// Sync MCP servers and skills from a git config repo into coding agents.
#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Set up this machine: machine.toml, repo access, schedule, shell hook, first apply.
    Init {
        /// Git url of the config repo; asked on the terminal when omitted.
        url: Option<String>,
        /// Branch, tag or full commit SHA to follow (default: main).
        #[arg(long = "ref")]
        git_ref: Option<String>,
        /// Active profile; repeat for several. Asked on the terminal when omitted.
        #[arg(long = "profile")]
        profiles: Vec<String>,
        /// Install the shell hook and apply without asking.
        #[arg(long)]
        yes: bool,
        /// Apply pending updates without asking, as `agsync apply --yes` does; the shell
        /// hook question stays. What was applied, skipped or failed is still printed.
        /// `silentUpdate: true` in agsync.yaml does the same.
        #[arg(long)]
        silent_update: bool,
    },
    /// Show applied and remote commits, pending changes, drift, conflicts and skips.
    Status,
    /// Show what the next apply would change, per agent.
    Diff,
    /// Apply the config repo to every agent found on this machine.
    Apply {
        /// Apply without asking; required when stdin is not a terminal.
        #[arg(long)]
        yes: bool,
        /// Replace manual installs (MCP, skill, plugin) whose name, kind and agent match an
        /// item of the config repo with its definition, and track them from now on.
        #[arg(long)]
        adopt: bool,
    },
    /// Apply again the commit applied before the current one, through the normal plan.
    Rollback {
        /// Apply without asking; required when stdin is not a terminal.
        #[arg(long)]
        yes: bool,
    },
    /// Read the remote only; record pending changes and notify once. Run by the scheduler.
    Check,
    /// Print the pending line; no network. Started by the shell profile.
    Hook {
        #[command(subcommand)]
        command: Option<HookCmd>,
    },
    /// Check git, the config repo, agents, requires, secrets and source repos.
    Doctor,
    /// Register, remove or show the periodic `agsync check`.
    Schedule {
        #[command(subcommand)]
        command: ScheduleCmd,
    },
    /// Back up and remove what APM, 1MCP and the agent-config scripts left here.
    MigrateLegacy {
        /// Remove without asking; required when stdin is not a terminal.
        #[arg(long)]
        yes: bool,
    },
    /// Remove every agsync entry from the agents, the schedule, the shell hook and the state.
    Uninstall {
        /// Uninstall without asking; required when stdin is not a terminal.
        #[arg(long)]
        yes: bool,
        /// Also delete the config and data dirs: secrets.env, cache and every backup.
        #[arg(long)]
        purge: bool,
    },
    /// Replace this binary with the latest release, for the CLI on its own (with Scoop, WinGet or the desktop app: tells how to update there).
    Update {
        /// Update without asking; required when stdin is not a terminal.
        #[arg(long)]
        yes: bool,
    },
    /// Manage secrets.env, the local file for `${VAR}` values.
    Secret {
        #[command(subcommand)]
        command: SecretCmd,
    },
    /// Check an agsync.yaml with the rules of apply, without applying; no machine.toml,
    /// secrets.env, agents or network needed.
    Validate {
        /// File to check.
        #[arg(default_value = "agsync.yaml")]
        path: std::path::PathBuf,
    },
    /// Start a stdio MCP server with the `env` its entry declares in the applied agsync.yaml,
    /// `${VAR}` read from the environment, then secrets.env; no network. Exits with its code.
    /// A `$agsync{VAR}` in the command is resolved the same way.
    McpRun {
        /// MCP name, as in agsync.yaml.
        name: String,
        /// Server command and its args, after `--`.
        #[arg(last = true, required = true)]
        command: Vec<String>,
    },
}

#[derive(Subcommand)]
enum HookCmd {
    /// Add `agsync hook` to the profile of each shell on this machine.
    Install {
        /// Install without asking; required when stdin is not a terminal.
        #[arg(long)]
        yes: bool,
    },
    /// Remove the agsync block from every shell profile.
    Remove,
}

#[derive(Subcommand)]
enum ScheduleCmd {
    /// Run `agsync check` every `check_interval_minutes` (Task Scheduler, systemd or cron).
    Install,
    /// Delete the periodic check.
    Remove,
    /// Show whether the check is registered and runs this binary.
    Status,
}

#[derive(Subcommand)]
enum SecretCmd {
    /// Store a value (read without echo from the terminal, or from stdin), then offer to
    /// reapply the agents and MCPs that use it.
    Set {
        /// Variable name, as used in `${NAME}`.
        name: String,
        /// Reapply the agents and MCPs that use it without asking.
        #[arg(long)]
        yes: bool,
    },
    /// Show the names defined in secrets.env (never the values).
    List,
}

impl Cmd {
    /// Commands that print the pending line on stderr first: all but the ones that
    /// handle `pending.json` themselves, `validate`, which knows no machine, and `mcp-run`,
    /// whose stderr the agent shows as the MCP's.
    fn warns_pending(&self) -> bool {
        !matches!(
            self,
            Cmd::Hook { .. }
                | Cmd::Check
                | Cmd::Apply { .. }
                | Cmd::Update { .. }
                | Cmd::Validate { .. }
                | Cmd::McpRun { .. }
        )
    }
}

/// Prints a line of the core: [`Stream::Out`] on stdout, [`Stream::Err`] on stderr.
fn print_line(stream: Stream, text: &str) {
    match stream {
        Stream::Out => println!("{text}"),
        Stream::Err => eprintln!("{text}"),
    }
}

fn main() {
    agsync_core::say::set_sink(print_line);
    let cli = Cli::parse();
    if cli.command.warns_pending() {
        agsync_core::hook::warn_pending();
    }
    let result = match cli.command {
        Cmd::Init {
            url,
            git_ref,
            profiles,
            yes,
            silent_update,
        } => init::init(url, git_ref, profiles, yes, silent_update),
        Cmd::Status => report::status().map(|()| true),
        Cmd::Diff => report::diff().map(|()| true),
        Cmd::Apply { yes, adopt } => apply::apply(from_flag(yes), adopt).map(|()| true),
        Cmd::Rollback { yes } => rollback::rollback(from_flag(yes)).map(|()| true),
        Cmd::Check => agsync_core::check::check().map(|()| true),
        Cmd::Hook { command } => match command {
            None => agsync_core::hook::hook().map(|()| true),
            Some(HookCmd::Install { yes }) => agsync_core::shell::install(from_flag(yes)),
            Some(HookCmd::Remove) => agsync_core::shell::remove().map(|()| true),
        },
        Cmd::Doctor => agsync_core::doctor::doctor(),
        Cmd::Schedule { command } => match command {
            ScheduleCmd::Install => agsync_core::schedule::install().map(|()| true),
            ScheduleCmd::Remove => agsync_core::schedule::remove().map(|()| true),
            ScheduleCmd::Status => agsync_core::schedule::status(),
        },
        Cmd::MigrateLegacy { yes } => agsync_core::legacy::migrate_legacy(from_flag(yes)),
        Cmd::Uninstall { yes, purge } => agsync_core::uninstall::uninstall(from_flag(yes), purge),
        Cmd::Update { yes } => agsync_core::self_update::update(from_flag(yes)),
        Cmd::Secret {
            command: SecretCmd::Set { name, yes },
        } => cmd::secret_set(&name, yes).map(|()| true),
        Cmd::Secret {
            command: SecretCmd::List,
        } => cmd::secret_list().map(|()| true),
        Cmd::Validate { path } => cmd::validate(&path).map(|()| true),
        Cmd::McpRun { name, command } => {
            agsync_core::mcp_run::run(&name, &command).map(|code| std::process::exit(code))
        }
    };
    match result {
        Ok(true) => {}
        Ok(false) => std::process::exit(1),
        Err(e) => {
            eprintln!("erro: {}", agsync_core::secret::redact(&format!("{e:#}")));
            std::process::exit(1);
        }
    }
}
