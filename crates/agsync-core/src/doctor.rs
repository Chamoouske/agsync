//! `agsync doctor`: checks what apply needs on this machine.

use serde::Serialize;

use crate::agent;
use crate::git::{self, Snapshot};
use crate::machine::Machine;
use crate::manifest::{Manifest, selected};
use crate::mcp::McpSpec;
use crate::paths::Dirs;
use crate::schedule::{self, Status};
use crate::secret::{self, Secrets};
use crate::source;

mod agsync_path;
mod exposed_config;
pub(crate) use exposed_config::shell_word;
mod wrapper_path;

/// How bad one check is; only `Problem` makes the exit code 1.
#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Ok,
    Info,
    Warn,
    Problem,
}

impl Level {
    fn label(self) -> &'static str {
        match self {
            Level::Ok => "ok      ",
            Level::Info => "info    ",
            Level::Warn => "AVISO   ",
            Level::Problem => "PROBLEMA ",
        }
    }
}

/// What a screen can offer to fix a check, when the fix is one command of the app.
#[derive(Serialize, Clone, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum Fix {
    /// The periodic check is not registered for this agsync: register it again.
    Schedule,
    /// `agsync.yaml` asks for this secret and nothing defines it: set it.
    Secret(String),
}

/// One line of `agsync doctor`.
#[derive(Serialize, Debug)]
pub struct Check {
    pub level: Level,
    pub text: String,
    /// Absent from the JSON when the check has no fix.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fix: Option<Fix>,
}

/// Every check in run order. `complete` is false when doctor stopped early, either on
/// an unreadable machine file or on `error`.
#[derive(Serialize, Default, Debug)]
pub struct Report {
    pub checks: Vec<Check>,
    pub complete: bool,
    pub error: Option<String>,
}

impl Report {
    /// Number of `Problem` checks.
    pub fn problems(&self) -> usize {
        let problems = self.checks.iter().filter(|c| c.level == Level::Problem);
        problems.count()
    }

    fn push(&mut self, level: Level, text: &str) {
        let text = text.to_string();
        self.checks.push(Check {
            level,
            text,
            fix: None,
        });
    }

    /// Marks the last check as fixable by `fix`.
    fn fixable(&mut self, fix: Fix) {
        if let Some(last) = self.checks.last_mut() {
            last.fix = Some(fix);
        }
    }

    /// The report with the secrets of its texts masked: what a window may show.
    pub fn redacted(mut self) -> Report {
        for check in &mut self.checks {
            check.text = crate::secret::redact(&check.text);
        }
        self.error = self.error.map(|e| crate::secret::redact(&e));
        self
    }

    fn ok(&mut self, text: &str) {
        self.push(Level::Ok, text);
    }

    fn info(&mut self, text: &str) {
        self.push(Level::Info, text);
    }

    fn warn(&mut self, text: &str) {
        self.push(Level::Warn, text);
    }

    fn problem(&mut self, text: &str) {
        self.push(Level::Problem, text);
    }
}

/// Runs every check and prints one line each. Returns true if nothing is wrong.
pub fn doctor() -> anyhow::Result<bool> {
    let report = report();
    print(&report);
    if let Some(error) = &report.error {
        anyhow::bail!("{error}");
    }
    Ok(report.problems() == 0)
}

/// Runs every check without printing.
pub fn report() -> Report {
    match crate::paths::current_exe() {
        Ok(exe) => report_for(Some(&exe)),
        Err(e) => Report {
            error: Some(format!("{e:#}")),
            ..Report::default()
        },
    }
}

/// [`report`] when the check is registered for `exe`, not for the running binary: the app
/// registers the CLI that sits next to it. With no CLI to judge it against (`None`), the
/// schedule is not checked here: judging it against the app would call the user's own task wrong.
pub fn report_for(exe: Option<&std::path::Path>) -> Report {
    let mut report = Report::default();
    match run(&mut report, exe) {
        Ok(complete) => report.complete = complete,
        Err(e) => report.error = Some(format!("{e:#}")),
    }
    report
}

fn print(report: &Report) {
    for check in &report.checks {
        crate::say::out!(
            "{}{}",
            check.level.label(),
            crate::secret::redact(&check.text)
        );
    }
    if !report.complete {
        return;
    }
    match report.problems() {
        0 => crate::say::out!("tudo certo"),
        problems => crate::say::out!("{problems} problema(s)"),
    }
}

fn run(checks: &mut Report, exe: Option<&std::path::Path>) -> anyhow::Result<bool> {
    if let Some(note) = crate::host::current().doctor_note() {
        checks.info(&note);
    }
    check_git(checks);
    let dirs = Dirs::from_env()?;
    check_version(checks);
    check_agents(checks);
    wrapper_path::check(checks, &dirs);
    check_secrets_file(checks, &dirs);
    check_backups(checks, &dirs);
    check_schedule(checks, exe);
    let machine = match Machine::load(&dirs.machine_file()) {
        Ok(machine) => machine,
        Err(e) => {
            checks.problem(&format!("{e:#}"));
            exposed_config::check(checks, &dirs, None);
            return Ok(false);
        }
    };
    let manifest = check_config_repo(checks, &machine);
    let items = match &manifest {
        Some(manifest) => check_items(checks, manifest, &machine.profiles, &dirs),
        None => Ok(()),
    };
    // Before the `?`: an unreadable secrets.env must not hide an exposed config.
    exposed_config::check(checks, &dirs, manifest.as_ref());
    items?;
    Ok(true)
}

/// What the Saúde screen shows: the redacted report and when it ran.
#[derive(Serialize, Debug)]
pub struct Health {
    pub report: Report,
    /// The schedule was judged against a CLI. False when there was none to judge it against, so
    /// a report with no problem does not say the schedule is fine.
    pub schedule_checked: bool,
    /// `YYYY-MM-DDTHH:MM:SSZ`
    pub ran_at: String,
}

/// Runs the checks for the check registered for `exe` (see [`report_for`]), with the texts redacted.
pub fn health_for(exe: Option<&std::path::Path>) -> Health {
    let report = report_for(exe).redacted();
    Health {
        report,
        schedule_checked: exe.is_some(),
        ran_at: crate::checklog::utc_now(),
    }
}

/// The answer of "Reinstalar agendamento": what registering did, and the doctor run after it.
#[derive(Serialize, Debug)]
pub struct Reinstalled {
    pub scheduling: crate::init::Scheduling,
    pub health: Health,
}

/// Registers the check of `exe` again and runs the doctor, so the screen shows the result.
pub fn reinstall_schedule(exe: &std::path::Path) -> Reinstalled {
    // The reason is a command's output, and a window shows it.
    let scheduling = match crate::init::schedule_exe(exe) {
        crate::init::Scheduling::Failed { reason } => crate::init::Scheduling::Failed {
            reason: crate::secret::redact(&reason),
        },
        done => done,
    };
    Reinstalled {
        scheduling,
        health: health_for(Some(exe)),
    }
}

/// Extra hint for git errors: TLS/certificate or authentication.
pub fn hint(error: &str) -> Option<&'static str> {
    let text = error.to_lowercase();
    let tls = ["ssl", "certificate", "tls", "schannel", "issuer"];
    let auth = [
        "authentication failed",
        "could not read username",
        "permission denied",
        "terminal prompts disabled",
        "access denied",
        "401",
        "403",
    ];
    if git::ssh_hint(&text).is_some() || git::timeout_hint(&text).is_some() {
        return None;
    }
    if tls.iter().any(|w| text.contains(w)) {
        return Some(
            "erro de TLS/certificado: aponte o git para a CA corporativa com \
             `git config --global http.sslCAInfo <ca.pem>` (nunca desligue a verificação)",
        );
    }
    if auth.iter().any(|w| text.contains(w)) {
        return Some(
            "erro de autenticação: o agsync roda o git sem prompt de senha (GIT_TERMINAL_PROMPT=0), \
             então a credencial precisa já estar salva: configure o credential helper ou um token \
             para este host, ou use chave SSH carregada no ssh-agent; teste com `git ls-remote <url>`",
        );
    }
    None
}

fn check_version(checks: &mut Report) {
    checks.info(&format!("agsync {}", crate::update::Version::current()));
    if let Some(warning) = agsync_path::warning(&crate::which::find_all("agsync")) {
        checks.warn(&warning);
    }
}

fn check_git(checks: &mut Report) {
    if let Err(reason) = crate::which::require("git") {
        checks.problem(&reason);
        return;
    }
    match git::git(&["--version"], None) {
        Ok(version) => checks.ok(version.trim()),
        Err(e) => checks.problem(&format!("git --version: {e:#}")),
    }
}

fn check_agents(checks: &mut Report) {
    let mut found = 0;
    for (name, detect) in agent::AGENTS {
        match detect() {
            Ok(adapter) => {
                found += 1;
                checks.ok(&format!("agente {name} detectado"));
                for note in adapter.doctor_notes() {
                    checks.warn(&format!("{name}: {note}"));
                }
            }
            Err(reason) => checks.info(&format!("agente {name}: {reason}")),
        }
    }
    if found == 0 {
        checks.problem("nenhum agente detectado; apply não teria onde escrever");
    }
}

fn check_secrets_file(checks: &mut Report, dirs: &Dirs) {
    let file = secret::file_path(&dirs.config);
    if !file.exists() {
        checks.info(&format!("{} não existe", file.display()));
        return;
    }
    if !file.is_file() {
        checks.problem(&format!("{} não é um arquivo comum", file.display()));
        return;
    }
    let fix = secret::file::chmod_fix(&file);
    let rewrite = "rode `agsync secret set <NOME>` para regravar com permissão restrita";
    check_private(checks, &file, fix.as_deref().unwrap_or(rewrite));
    let key = secret::key::path(&dirs.config);
    if key.is_file() {
        check_private(
            checks,
            &key,
            "apague o arquivo: o próximo `agsync apply` cria outro",
        );
    }
}

/// What to tell instead of a fix that needs `chmod`, when the disk of `folder` refuses it.
fn open_disk(folder: Option<&std::path::Path>) -> Option<&'static str> {
    let folder = folder?;
    (!crate::atomic::keeps_private(folder)).then_some(
        "a permissão não pode ser restringida nesse disco (vfat ou CIFS: quem decide são as opções da montagem)",
    )
}

fn check_private(checks: &mut Report, file: &std::path::Path, fix: &str) {
    match secret::file::is_private(file) {
        Ok(true) => checks.ok(&format!("{} acessível só pelo usuário", file.display())),
        Ok(false) => checks.problem(&format!(
            "{} pode ser lido por outros usuários; {}",
            file.display(),
            // A link is closed where it leads.
            open_disk(
                std::fs::canonicalize(file)
                    .ok()
                    .as_deref()
                    .and_then(|t| t.parent())
            )
            .unwrap_or(fix)
        )),
        Err(e) => checks.problem(&format!("permissão de {}: {e:#}", file.display())),
    }
}

fn check_backups(checks: &mut Report, dirs: &Dirs) {
    let dir = dirs.backups();
    // Before anything is asked of it: the question writes a file in the folder.
    if let Err(e) = crate::own::check_folder(&dir) {
        checks.problem(&format!("{e:#}"));
        return;
    }
    if !dir.is_dir() {
        return;
    }
    match secret::file::is_private(&dir) {
        Ok(true) => checks.ok(&format!("{} acessível só pelo usuário", dir.display())),
        Ok(false) => checks.problem(&format!(
            "{} pode ser lida por outros usuários e guarda cópias de configs com segredos; {}",
            dir.display(),
            open_disk(Some(&dir))
                .unwrap_or("o próximo `agsync apply` com mudanças restringe a pasta")
        )),
        Err(e) => checks.problem(&format!("permissão de {}: {e:#}", dir.display())),
    }
}

fn check_schedule(checks: &mut Report, exe: Option<&std::path::Path>) {
    let Some(exe) = exe else {
        checks.info(
            "agendamento não verificado aqui (a CLI agsync não está ao lado do app); instale a CLI e rode `agsync init` no terminal",
        );
        return;
    };
    // Missing or registered for another agsync: registering it again is the fix.
    match schedule::for_this_machine().status(exe) {
        Ok(found @ Status::Current) => checks.ok(&schedule::describe(&found, exe)),
        Ok(found @ Status::Missing) => {
            checks.warn(&schedule::describe(&found, exe));
            checks.fixable(Fix::Schedule);
        }
        Ok(found @ Status::Other(_)) => {
            checks.problem(&schedule::describe(&found, exe));
            checks.fixable(Fix::Schedule);
        }
        Err(e) => checks.problem(&format!("agendamento: {e:#}")),
    }
}

fn check_remote(checks: &mut Report, what: &str, url: &str, git_ref: &str) -> Option<String> {
    match git::resolve(url, git_ref) {
        Ok(sha) => {
            checks.ok(&format!("{what}: {url} ({git_ref} = {sha})"));
            Some(sha)
        }
        Err(e) => {
            let text = format!("{e:#}");
            let extra = hint(&text).map(|h| format!("; {h}")).unwrap_or_default();
            checks.problem(&format!("{what}: {url} inacessível: {text}{extra}"));
            None
        }
    }
}

fn check_config_repo(checks: &mut Report, machine: &Machine) -> Option<Manifest> {
    let sha = check_remote(checks, "repo de config", &machine.repo, &machine.git_ref)?;
    let snapshot = match Snapshot::fetch(&machine.repo, &machine.git_ref, &sha) {
        Ok(snapshot) => snapshot,
        Err(e) => {
            checks.problem(&format!("snapshot do repo de config: {e:#}"));
            return None;
        }
    };
    let parsed =
        crate::manifest::read_text(snapshot.path()).and_then(|text| Manifest::parse(&text));
    let _ = snapshot.close();
    match parsed {
        Ok(manifest) => {
            checks.ok("agsync.yaml válido");
            Some(manifest)
        }
        Err(e) => {
            checks.problem(&format!("{e:#}"));
            None
        }
    }
}

fn check_items(
    checks: &mut Report,
    manifest: &Manifest,
    active: &[String],
    dirs: &Dirs,
) -> anyhow::Result<()> {
    let secrets = Secrets::load(&secret::file_path(&dirs.config))?;
    for (name, mcp) in &manifest.mcps {
        let mcp = &mcp.value;
        if !selected(&mcp.profiles, active) {
            continue;
        }
        if let Some(src) = &mcp.source {
            let git_ref = src.git_ref.as_deref().unwrap_or_default();
            check_remote(checks, &format!("mcp {name}"), &src.git, git_ref);
            let missing = source::missing_requires(&src.requires);
            if missing.is_empty() && !src.requires.is_empty() {
                checks.ok(&format!("mcp {name}: requires {}", src.requires.join(", ")));
            }
            if !missing.is_empty() {
                checks.problem(&format!(
                    "mcp {name}: requires ausente no PATH: {}",
                    missing.join(", ")
                ));
            }
        }
        for var in McpSpec::from_manifest(mcp).secret_refs() {
            match secrets.lookup(&var) {
                Some((origin, _)) => {
                    checks.ok(&format!("mcp {name}: segredo {var} ({})", origin.label()))
                }
                None => {
                    checks.problem(&format!(
                        "mcp {name}: {}",
                        crate::deliver::missing_hint(&var)
                    ));
                    checks.fixable(Fix::Secret(var));
                }
            }
        }
    }
    for skill in &manifest.skills {
        let skill = &skill.value;
        let (Some(url), Some(git_ref)) = (&skill.git, &skill.git_ref) else {
            continue;
        };
        if selected(&skill.profiles, active) {
            check_remote(checks, &format!("skill {}", skill.name()), url, git_ref);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_serializes_to_json() {
        let mut report = Report::default();
        report.ok("agente codex detectado");
        report.warn("agendamento ausente");
        report.problem("mcp x: segredo Y ausente");
        report.complete = true;
        assert_eq!(report.problems(), 1);
        let json = serde_json::to_value(&report).unwrap();
        let expected = serde_json::json!({
            "checks": [
                {"level": "ok", "text": "agente codex detectado"},
                {"level": "warn", "text": "agendamento ausente"},
                {"level": "problem", "text": "mcp x: segredo Y ausente"},
            ],
            "complete": true,
            "error": null,
        });
        assert_eq!(json, expected);
    }

    #[test]
    fn hints_for_tls_and_auth() {
        let tls = "git ls-remote falhou: fatal: unable to access 'https://git.corp/x/': SSL certificate problem: unable to get local issuer certificate";
        assert!(hint(tls).unwrap().contains("http.sslCAInfo"));
        assert!(!hint(tls).unwrap().contains("sslVerify"));
        let auth = "fatal: Authentication failed for 'https://git.corp/x/'";
        assert!(hint(auth).unwrap().contains("autenticação"));
        let no_prompt =
            "fatal: could not read Username for 'https://git.corp': terminal prompts disabled";
        assert!(hint(no_prompt).unwrap().contains("GIT_TERMINAL_PROMPT=0"));
        assert!(hint("fatal: repository not found").is_none());
    }

    #[test]
    fn ssh_failure_shows_the_agent_hint_once() {
        let text = "git ls-remote falhou: git@host: Permission denied (publickey).";
        let ssh = git::ssh_hint(text).unwrap();
        assert!(ssh.contains("ssh-add"));
        assert!(ssh.contains("cadastrada no servidor"));
        assert!(hint(text).is_none());
    }

    #[test]
    fn a_timeout_gets_no_tls_or_auth_hint() {
        let ssl =
            "git fetch falhou: error: RPC failed; curl 56 OpenSSL SSL_read: Connection timed out";
        assert!(hint(ssl).is_none());
        let slow = "git ls-remote falhou: fatal: unable to access 'https://h/x/': Failed to connect to h port 443 after 21401 ms: Timed out";
        assert!(hint(slow).is_none());
    }
}
