//! Remote repo access through the system `git` binary.

use std::path::{Path, PathBuf};
use std::process::Stdio;

use anyhow::Context;

use crate::tmp::TempDir;

/// True for a full 40-character hex commit SHA.
pub fn is_full_sha(text: &str) -> bool {
    text.len() == 40 && text.chars().all(|c| c.is_ascii_hexdigit())
}

/// True for something that looks like an abbreviated SHA (7 to 39 hex chars).
pub fn is_short_sha(text: &str) -> bool {
    (7..40).contains(&text.len()) && text.chars().all(|c| c.is_ascii_hexdigit())
}

/// Commit SHA for `git_ref`: a full SHA is returned as is, else asked to `git ls-remote`.
pub fn resolve(url: &str, git_ref: &str) -> anyhow::Result<String> {
    refuse_option(url, git_ref)?;
    if is_full_sha(git_ref) {
        return Ok(git_ref.to_lowercase());
    }
    if is_short_sha(git_ref) {
        anyhow::bail!("ref '{git_ref}' parece SHA abreviado; use o SHA completo (40 caracteres)");
    }
    ls_remote(url, git_ref)
}

/// Every `(url, ref)` asked in one run, answered once: the same source named by several
/// MCPs, skills and imports, or by the check and then the plan, is one `ls-remote`. An
/// error is kept too, so the same source fails the same way each time it is asked.
///
/// [`Resolver::prefetch`] asks many sources at once; the answers are then read one by one,
/// in the order the caller asks, so errors do not depend on which answered first.
#[derive(Debug, Default)]
pub struct Resolver {
    shas: std::sync::Mutex<std::collections::BTreeMap<(String, String), Answer>>,
}

type Answer = Result<String, String>;

/// Remotes asked at the same time by [`Resolver::prefetch`]. Few, because a server may
/// refuse many ssh connections at once (`MaxStartups`).
const PARALLEL_ASKS: usize = 8;

impl Resolver {
    /// [`resolve`], asked to the remote at most once per `url` and `git_ref`.
    pub fn resolve(&self, url: &str, git_ref: &str) -> anyhow::Result<String> {
        self.resolve_with(url, git_ref, resolve)
    }

    fn resolve_with(
        &self,
        url: &str,
        git_ref: &str,
        ask: impl FnOnce(&str, &str) -> anyhow::Result<String>,
    ) -> anyhow::Result<String> {
        let key = (url.to_string(), git_ref.to_string());
        if let Some(known) = self.known(&key) {
            return known.map_err(anyhow::Error::msg);
        }
        let answer = ask(url, git_ref).map_err(|e| format!("{e:#}"));
        self.lock().insert(key, answer.clone());
        answer.map_err(anyhow::Error::msg)
    }

    /// Asks every distinct pair not answered yet, up to 8 at a time, and keeps the answers
    /// (errors too) for [`Resolver::resolve`]. Nothing is returned: the caller asks again
    /// in its own order.
    pub fn prefetch(&self, pairs: &[(String, String)]) {
        self.prefetch_with(pairs, PARALLEL_ASKS, resolve);
    }

    fn prefetch_with(
        &self,
        pairs: &[(String, String)],
        limit: usize,
        ask: impl Fn(&str, &str) -> anyhow::Result<String> + Sync,
    ) {
        let mut todo: Vec<&(String, String)> = Vec::new();
        for pair in pairs {
            if !todo.contains(&pair) && self.known(pair).is_none() {
                todo.push(pair);
            }
        }
        if todo.len() < 2 {
            return;
        }
        let next = std::sync::atomic::AtomicUsize::new(0);
        std::thread::scope(|scope| {
            for _ in 0..limit.min(todo.len()) {
                scope.spawn(|| {
                    loop {
                        let at = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                        let Some((url, git_ref)) = todo.get(at) else {
                            break;
                        };
                        let _ = self.resolve_with(url, git_ref, &ask);
                    }
                });
            }
        });
    }

    fn known(&self, key: &(String, String)) -> Option<Answer> {
        self.lock().get(key).cloned()
    }

    fn lock(
        &self,
    ) -> std::sync::MutexGuard<'_, std::collections::BTreeMap<(String, String), Answer>> {
        self.shas.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// Commit SHA that `git_ref` (branch or tag) points to on the remote. Only the exact name
/// counts: `ls-remote main` also lists `feature/main`. A branch and a tag of the same name at
/// different commits are an error: whoever can create one could take the place of the other.
/// A ref written as `refs/...` (or `HEAD`) is that one only.
pub fn ls_remote(url: &str, git_ref: &str) -> anyhow::Result<String> {
    refuse_option(url, git_ref)?;
    let full = git_ref.starts_with("refs/") || git_ref == "HEAD";
    let names = if full {
        vec![git_ref.to_string()]
    } else {
        vec![
            format!("refs/heads/{git_ref}"),
            format!("refs/tags/{git_ref}"),
        ]
    };
    // An annotated tag is listed twice: the tag object and, as `^{}`, its commit.
    let peeled: Vec<String> = names.iter().map(|name| format!("{name}^{{}}")).collect();
    let mut args = vec!["ls-remote", "--end-of-options", url];
    args.extend(names.iter().chain(&peeled).map(String::as_str));
    let out = network(&args, None)?;
    let refs: Vec<(&str, &str)> = out.lines().filter_map(|l| l.split_once('\t')).collect();
    let sha_of = |want: &str| {
        let found = refs.iter().find(|(_, name)| *name == want);
        found.map(|(sha, _)| sha.to_string())
    };
    let mut shas: Vec<String> = names
        .iter()
        .zip(&peeled)
        .filter_map(|(name, peeled)| sha_of(peeled).or_else(|| sha_of(name)))
        .collect();
    shas.dedup();
    if shas.len() > 1 {
        anyhow::bail!(
            "ref '{git_ref}' é ambígua em {url}: branch e tag em commits diferentes; \
             escreva 'refs/heads/{git_ref}' ou 'refs/tags/{git_ref}'"
        );
    }
    let short_path = git_ref.starts_with("heads/") || git_ref.starts_with("tags/");
    let hint = if short_path {
        format!("; escreva 'refs/{git_ref}'")
    } else {
        String::new()
    };
    shas.pop()
        .with_context(|| format!("ref '{git_ref}' não encontrada em {url}{hint}"))
}

/// Shallow checkout of exactly `sha` into `dest` (created; must not hold a repo yet).
///
/// Fetches the SHA directly. If the server refuses that, clones `git_ref` shallowly
/// and checks that it still points to `sha`.
pub fn checkout(url: &str, git_ref: &str, sha: &str, dest: &Path) -> anyhow::Result<()> {
    refuse_option(url, git_ref)?;
    std::fs::create_dir_all(dest).with_context(|| format!("criar {}", dest.display()))?;
    // Asked before `git`, whose own message depends on the language and names no way out.
    if crate::atomic::refuses_chmod(dest) {
        let _ = std::fs::remove_dir(dest);
        anyhow::bail!(
            "o git não consegue criar um repositório em {}: o disco recusa mudar permissão \
             (vfat ou CIFS montado em nome de outro usuário). Monte o disco com o `uid` do seu \
             usuário ou ponha os dados do agsync em outro disco (variável AGSYNC_DATA_DIR)",
            dest.display()
        );
    }
    let fetched = fetch_sha(url, sha, dest);
    if fetched.is_ok() {
        return Ok(());
    }
    std::fs::remove_dir_all(dest).with_context(|| format!("limpar {}", dest.display()))?;
    if is_full_sha(git_ref) {
        return fetched.context("o servidor recusou fetch por SHA");
    }
    clone_ref(url, git_ref, sha, dest)
}

fn fetch_sha(url: &str, sha: &str, dest: &Path) -> anyhow::Result<()> {
    git(&["init", "-q"], Some(dest))?;
    git(&["config", "core.autocrlf", "false"], Some(dest))?;
    let args = [
        "fetch",
        "-q",
        "--depth",
        "1",
        "--no-tags",
        "--end-of-options",
        url,
        sha,
    ];
    network(&args, Some(dest))?;
    git(&["checkout", "-q", "FETCH_HEAD"], Some(dest))?;
    Ok(())
}

fn clone_ref(url: &str, git_ref: &str, sha: &str, dest: &Path) -> anyhow::Result<()> {
    // `--branch` takes the short name only; the SHA check below covers the difference.
    let branch = git_ref
        .strip_prefix("refs/heads/")
        .or_else(|| git_ref.strip_prefix("refs/tags/"))
        .unwrap_or(git_ref);
    // `network` runs in a neutral directory, so `dest` must not depend on where agsync runs.
    let absolute = std::path::absolute(dest).unwrap_or_else(|_| dest.to_path_buf());
    let dest_text = absolute.to_string_lossy().to_string();
    network(
        &[
            "-c",
            "core.autocrlf=false",
            "clone",
            "--quiet",
            "--depth",
            "1",
            "--single-branch",
            // A local repo would share its objects, and `own::give_tree` would change their owner.
            "--no-hardlinks",
            "--no-tags",
            "--config",
            "core.autocrlf=false",
            "--branch",
            branch,
            "--end-of-options",
            url,
            &dest_text,
        ],
        None,
    )?;
    let head = git(&["rev-parse", "HEAD"], Some(dest))?.trim().to_string();
    if head != sha {
        anyhow::bail!(
            "'{git_ref}' mudou durante a leitura (esperado {sha}, veio {head}); rode o comando de novo"
        );
    }
    Ok(())
}

/// Refuses a url or ref that `git` would read as an option (`--upload-pack=...`
/// runs a command).
fn refuse_option(url: &str, git_ref: &str) -> anyhow::Result<()> {
    if url.starts_with('-') {
        anyhow::bail!("url git '{url}' começa com -; recusada");
    }
    if git_ref.starts_with('-') {
        anyhow::bail!("ref '{git_ref}' começa com -; recusada");
    }
    Ok(())
}

/// [`git`] for commands that reach a remote: the `ext::` transport, which runs a
/// command, stays off whatever the user's git config says.
///
/// Ssh runs in batch mode too: a key with a passphrase outside the ssh-agent fails
/// fast, with a hint, instead of asking for the passphrase or hanging.
///
/// A remote that stops answering fails too, instead of holding `agsync.lock`: an HTTP
/// transfer silent for 60 s and, when the ssh is OpenSSH, a connection not made in 30 s
/// or a server silent for 45 s.
///
/// The ssh settings of git config are those of the system and the user, never of a repo (see
/// [`config_ssh`]), and are read once per process; the `GIT_SSH*` variables are read on every
/// call. Without a `cwd` git runs in the temp directory, not where agsync runs: the config of a
/// repo there (`core.sshCommand` runs a command, `ssh.variant`, `url.*.insteadOf`) is not the
/// user's setup.
pub fn network(args: &[&str], cwd: Option<&Path>) -> anyhow::Result<String> {
    network_with(args, cwd, &SshSetup::global())
}

fn network_with(args: &[&str], cwd: Option<&Path>, ssh: &SshSetup) -> anyhow::Result<String> {
    let mut all = vec![
        "-c",
        "protocol.ext.allow=never",
        "-c",
        "http.lowSpeedLimit=1",
        "-c",
        "http.lowSpeedTime=60",
    ];
    all.extend_from_slice(args);
    let command = ssh.batch();
    let neutral = std::env::temp_dir();
    run(&all, cwd.or(Some(&neutral)), command.as_deref()).map_err(|e| {
        let text = format!("{e:#}");
        match ssh_hint(&text).or_else(|| timeout_hint(&text)) {
            Some(hint) => anyhow::anyhow!("{text}; {hint}"),
            None => e,
        }
    })
}

/// The user's ssh setup for git: environment first, then git config.
#[derive(Debug, Default)]
struct SshSetup {
    env_command: Option<String>,
    env_program: bool,
    env_variant: Option<String>,
    command: Option<String>,
    variant: Option<String>,
}

impl SshSetup {
    /// The setup with the git config of the repo in `cwd`, the one [`config_ssh`] leaves out.
    #[cfg(test)]
    fn read(cwd: Option<&Path>) -> SshSetup {
        let text = git(&["config", "--get-regexp", SSH_KEYS], cwd).unwrap_or_default();
        let (command, variant) = ssh_values(&text);
        SshSetup::with_config(command, variant)
    }

    /// The setup with the system and user git config, read once per process. A read that fails
    /// is not kept: that call goes without the config and the next one reads it again.
    fn global() -> SshSetup {
        static CONFIG: ConfigCache = ConfigCache::new();
        let (command, variant) = CONFIG.get(|| config_ssh(&[], None));
        SshSetup::with_config(command, variant)
    }

    fn with_config(command: Option<String>, variant: Option<String>) -> SshSetup {
        SshSetup {
            env_command: std::env::var("GIT_SSH_COMMAND").ok(),
            env_program: std::env::var_os("GIT_SSH").is_some(),
            env_variant: std::env::var("GIT_SSH_VARIANT").ok(),
            command,
            variant,
        }
    }

    /// `GIT_SSH_COMMAND` for a network call: the user's ssh command (env, then
    /// `core.sshCommand`, else `ssh`) with `-o BatchMode=yes` and the connect and
    /// keepalive timeouts appended. `None` keeps
    /// git's own choice when the ssh may not be OpenSSH: a `GIT_SSH` program, plink,
    /// or an ssh variant other than `ssh`.
    fn batch(&self) -> Option<String> {
        let base = match given(&self.env_command) {
            Some(command) => command,
            None if self.env_program => return None,
            None => given(&self.command).unwrap_or_else(|| "ssh".to_string()),
        };
        let variant = given(&self.env_variant)
            .or_else(|| given(&self.variant))
            .unwrap_or_else(|| "auto".to_string())
            .to_lowercase();
        let openssh = match variant.as_str() {
            "ssh" => true,
            "auto" => !is_plink(&base),
            _ => false,
        };
        openssh.then(|| {
            format!("{base} -o BatchMode=yes -o ConnectTimeout=30 -o ServerAliveInterval=15")
        })
    }
}

type SshConfig = (Option<String>, Option<String>);

/// The ssh settings of git config, kept once they were read.
struct ConfigCache(std::sync::Mutex<Option<SshConfig>>);

impl ConfigCache {
    const fn new() -> ConfigCache {
        ConfigCache(std::sync::Mutex::new(None))
    }

    /// What was kept, else what `read` gives, kept. A failed `read` is kept as nothing: a
    /// `git config` that failed for a moment must not mean "no ssh settings" for the whole
    /// process, as a missing key does.
    fn get(&self, read: impl FnOnce() -> anyhow::Result<SshConfig>) -> SshConfig {
        let mut kept = self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(config) = &*kept {
            return config.clone();
        }
        match read() {
            Ok(config) => kept.insert(config).clone(),
            Err(_) => SshConfig::default(),
        }
    }
}

/// What `git config --get-regexp` matches: the keys of the ssh setup.
const SSH_KEYS: &str = r"^(core\.sshcommand|ssh\.variant)$";

/// `core.sshCommand` and `ssh.variant` from the system and the user git config, the user's
/// winning, and from no repo: a repo the process happens to run in is neither the user's setup
/// nor trusted by it. `--includes` follows the `[include]` of those files, as plain `git config`
/// does (a scope flag turns it off); `includeIf "gitdir:"` rules depend on a repo, so they do not
/// apply here. `env` and `cwd` are for the test; a key that is not there is no error,
/// anything else `git config` fails with is.
fn config_ssh(env: &[(&str, &Path)], cwd: Option<&Path>) -> anyhow::Result<SshConfig> {
    let mut text = String::new();
    for scope in ["--system", "--global"] {
        text.push_str(&config_scope(scope, env, cwd)?);
    }
    Ok(ssh_values(&text))
}

fn config_scope(scope: &str, env: &[(&str, &Path)], cwd: Option<&Path>) -> anyhow::Result<String> {
    let mut cmd = crate::process::command(git_exe()?);
    cmd.args(["config", scope, "--includes", "--get-regexp", SSH_KEYS])
        .stdin(Stdio::null());
    for (name, value) in env {
        cmd.env(name, value);
    }
    if let Some(dir) = cwd {
        cmd.current_dir(dir);
    }
    let out = cmd.output().context("executar git (está no PATH?)")?;
    match out.status.code() {
        Some(0) => Ok(String::from_utf8_lossy(&out.stdout).into_owned()),
        // Exit 1: no key of the pattern in this scope.
        Some(1) => Ok(String::new()),
        _ => anyhow::bail!(
            "git config {scope} falhou: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ),
    }
}

/// The last `core.sshCommand` and `ssh.variant` of `git config --get-regexp` lines.
fn ssh_values(config: &str) -> SshConfig {
    let value = |key: &str| {
        config
            .lines()
            .filter_map(|line| line.split_once(' '))
            .filter(|(k, _)| *k == key)
            .map(|(_, v)| v.to_string())
            .next_back()
    };
    (value("core.sshcommand"), value("ssh.variant"))
}

fn given(text: &Option<String>) -> Option<String> {
    let text = text.as_deref()?.trim();
    (!text.is_empty()).then(|| text.to_string())
}

/// True when the program of an ssh command is plink or tortoiseplink.
fn is_plink(command: &str) -> bool {
    let program = match command.strip_prefix(['"', '\'']) {
        Some(rest) => rest.split(['"', '\'']).next(),
        None => command.split_whitespace().next(),
    };
    let file = program
        .unwrap_or("")
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or("");
    let file = file.to_lowercase();
    let name = file.strip_suffix(".exe").unwrap_or(&file);
    name == "plink" || name == "tortoiseplink"
}

/// Hint for an ssh failure caused by running without prompts.
pub fn ssh_hint(error: &str) -> Option<&'static str> {
    let text = error.to_lowercase();
    if text.contains("permission denied (publickey") {
        return Some(
            "o agsync roda o ssh sem prompt (BatchMode=yes): se a chave tem passphrase, carregue-a \
             no ssh-agent (`ssh-add <chave>`); se não, confira se a chave pública está cadastrada \
             no servidor; teste com `ssh -o BatchMode=yes -T <host>`",
        );
    }
    if text.contains("host key verification failed") {
        return Some(
            "o agsync roda o ssh sem prompt (BatchMode=yes): aceite a chave do host antes, \
             com `ssh -T <host>` uma vez no terminal",
        );
    }
    None
}

/// Hint for a network call that gave up on a remote that stopped answering.
pub fn timeout_hint(error: &str) -> Option<&'static str> {
    let text = error.to_lowercase();
    let marks = [
        "operation too slow",
        "timed out",
        "timeout, server",
        "curl 28",
    ];
    if !marks.iter().any(|m| text.contains(m)) {
        return None;
    }
    Some("tempo esgotado falando com o remoto: confira rede, DNS, VPN ou proxy e rode de novo")
}

/// Checkout of the config repo: a temp dir deleted on drop, or a cache entry kept.
#[derive(Debug)]
pub struct Snapshot {
    dir: Option<TempDir>,
    path: PathBuf,
    pub commit: String,
}

impl Snapshot {
    /// Checks out exactly `sha` (resolved from `git_ref`) into a fresh temp dir.
    pub fn fetch(url: &str, git_ref: &str, sha: &str) -> anyhow::Result<Snapshot> {
        let dir = TempDir::new("agsync-snapshot")?;
        checkout(url, git_ref, sha, dir.path())?;
        Ok(Snapshot {
            path: dir.path().to_path_buf(),
            dir: Some(dir),
            commit: sha.to_string(),
        })
    }

    /// Files of `url` at `sha` from the cache in `cache`, checked out only on a miss
    /// (see [`crate::snapshot_cache`]). Closing it keeps the entry.
    pub fn cached(cache: &Path, url: &str, git_ref: &str, sha: &str) -> anyhow::Result<Snapshot> {
        refuse_option(url, git_ref)?;
        let path = crate::snapshot_cache::open(cache, url, git_ref, sha)?;
        Ok(Snapshot {
            dir: None,
            path,
            commit: sha.to_string(),
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Deletes a temp snapshot, reporting failure; a cached one stays.
    pub fn close(self) -> anyhow::Result<()> {
        let Some(dir) = self.dir else {
            return Ok(());
        };
        let path = self.path.display().to_string();
        dir.close()
            .with_context(|| format!("apagar snapshot {path}"))
    }
}

/// Runs `git` and returns stdout; the error carries git's stderr.
///
/// Git never prompts for credentials here (`GIT_TERMINAL_PROMPT=0`, no Git
/// Credential Manager dialog, no ssh askpass): a missing credential fails fast instead of hanging.
/// The binary is the one [`crate::which::find`] picks, never a Windows `git` seen
/// from WSL.
pub fn git(args: &[&str], cwd: Option<&Path>) -> anyhow::Result<String> {
    run(args, cwd, None)
}

/// Path of `git`, looked up once per process: `PATH` does not change under a running agsync.
/// A failed lookup is not kept, so the next call reports it again.
fn git_exe() -> anyhow::Result<&'static Path> {
    static GIT: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    if let Some(exe) = GIT.get() {
        return Ok(exe);
    }
    let exe = crate::which::require("git").map_err(anyhow::Error::msg)?;
    Ok(GIT.get_or_init(|| exe))
}

fn run(args: &[&str], cwd: Option<&Path>, ssh: Option<&str>) -> anyhow::Result<String> {
    let mut cmd = crate::process::command(git_exe()?);
    cmd.args(args)
        .stdin(Stdio::null())
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GCM_INTERACTIVE", "never")
        .env("SSH_ASKPASS_REQUIRE", "never");
    if let Some(ssh) = ssh {
        cmd.env("GIT_SSH_COMMAND", ssh);
    }
    if let Some(dir) = cwd {
        cmd.current_dir(dir);
    }
    let out = cmd.output().context("executar git (está no PATH?)")?;
    if !out.status.success() {
        let command = args
            .iter()
            .find(|a| !a.starts_with('-') && !a.contains('='))
            .unwrap_or(&"");
        anyhow::bail!(
            "git {command} falhou: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&out.stdout).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(dir: &Path, args: &[&str]) -> String {
        let mut all = vec![
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "tag.gpgsign=false",
        ];
        all.extend_from_slice(args);
        git(&all, Some(dir)).unwrap()
    }

    fn remote_with_two_commits() -> (TempDir, String, String, String) {
        let remote = TempDir::new("agsync-test").unwrap();
        let r = remote.path();
        run(r, &["init", "-q", "-b", "main"]);
        std::fs::write(r.join("agsync.yaml"), "version: 1\n").unwrap();
        run(r, &["add", "."]);
        run(r, &["commit", "-q", "-m", "one"]);
        run(r, &["tag", "-a", "v1", "-m", "tag"]);
        let first = run(r, &["rev-parse", "HEAD"]).trim().to_string();
        std::fs::write(r.join("agsync.yaml"), "version: 1\nprofiles: []\n").unwrap();
        run(r, &["commit", "-q", "-am", "two"]);
        let head = run(r, &["rev-parse", "HEAD"]).trim().to_string();
        let url = r.to_string_lossy().to_string();
        (remote, url, first, head)
    }

    #[cfg(unix)]
    #[test]
    fn checkout_on_a_disk_that_refuses_chmod_says_why_and_leaves_nothing() {
        const EPERM: i32 = 1;
        let (_remote, url, _, head) = remote_with_two_commits();
        let tmp = TempDir::new("agsync-test").unwrap();
        let dest = tmp.path().join("co");
        crate::atomic::tests::REFUSAL.set(Some(EPERM));
        let e = checkout(&url, "main", &head, &dest)
            .unwrap_err()
            .to_string();
        assert!(
            e.contains("recusa mudar permissão") && e.contains("AGSYNC_DATA_DIR"),
            "{e}"
        );
        assert!(!dest.exists());
        checkout(&url, "main", &head, &dest).unwrap();
    }

    #[test]
    fn resolve_refs() {
        let (_remote, url, first, head) = remote_with_two_commits();
        assert_eq!(resolve(&url, "main").unwrap(), head);
        assert_eq!(resolve(&url, "v1").unwrap(), first);
        assert_eq!(resolve(&url, &first.to_uppercase()).unwrap(), first);
        assert!(resolve(&url, "nope").is_err());
        let short = resolve(&url, &first[..10]).unwrap_err().to_string();
        assert!(short.contains("abreviado"), "{short}");
    }

    #[test]
    fn a_ref_matches_only_its_exact_name() {
        let (remote, url, first, head) = remote_with_two_commits();
        let dir = remote.path().to_path_buf();
        let tag_first = |args: &[&str]| run(&dir, &[args, &[first.as_str()]].concat());
        let missing = |name: &str| {
            let e = resolve(&url, name).unwrap_err().to_string();
            assert!(e.contains("não encontrada"), "{name}: {e}");
        };

        // Only names that end in the ref: none is the ref.
        tag_first(&["branch", "feature/only"]);
        tag_first(&["tag", "-a", "x/v9", "-m", "x"]);
        missing("only");
        missing("v9");
        missing("heads/main");
        let hint = resolve(&url, "heads/main").unwrap_err().to_string();
        assert!(hint.contains("escreva 'refs/heads/main'"), "{hint}");

        // `feature/main` and `x/v2` sort before `main` and `v2`, at another commit.
        tag_first(&["branch", "feature/main"]);
        assert_eq!(resolve(&url, "main").unwrap(), head);
        assert_eq!(resolve(&url, "refs/heads/main").unwrap(), head);
        assert_eq!(resolve(&url, "HEAD").unwrap(), head);
        tag_first(&["tag", "-a", "x/v2", "-m", "x"]);
        run(&dir, &["tag", "v2", &head]);
        assert_eq!(resolve(&url, "v2").unwrap(), head);
        run(&dir, &["tag", "-a", "v3", "-m", "three", &head]);
        assert_eq!(resolve(&url, "v3").unwrap(), head);
        assert_eq!(resolve(&url, "refs/tags/v3").unwrap(), head);

        // Same name for a branch and a tag at different commits: neither is safe to guess.
        for (name, annotated) in [("main", true), ("light", false), ("noted", true)] {
            if name != "main" {
                run(&dir, &["branch", name, &head]);
            }
            if annotated {
                tag_first(&["tag", "-a", name, "-m", name]);
            } else {
                tag_first(&["tag", name]);
            }
            let e = resolve(&url, name).unwrap_err().to_string();
            assert!(e.contains(&format!("refs/heads/{name}")), "{name}: {e}");
            assert!(e.contains(&format!("refs/tags/{name}")), "{name}: {e}");
            let branch = format!("refs/heads/{name}");
            assert_eq!(resolve(&url, &branch).unwrap(), head);
            let tag = format!("refs/tags/{name}");
            assert_eq!(resolve(&url, &tag).unwrap(), first);
        }

        // Same name at the same commit is not ambiguous.
        for (name, annotated) in [("same-light", false), ("same-noted", true)] {
            run(&dir, &["branch", name, &head]);
            if annotated {
                run(&dir, &["tag", "-a", name, "-m", name, &head]);
            } else {
                run(&dir, &["tag", name, &head]);
            }
            assert_eq!(resolve(&url, name).unwrap(), head, "{name}");
        }
    }

    #[test]
    fn a_full_ref_can_be_cloned_when_the_server_refuses_the_sha() {
        let (remote, url, _first, head) = remote_with_two_commits();
        let dest = remote.path().join(".clone");
        clone_ref(&url, "refs/heads/main", &head, &dest).unwrap();
        assert!(dest.join("agsync.yaml").is_file());
    }

    #[test]
    fn snapshot_holds_exact_sha() {
        let (_remote, url, first, head) = remote_with_two_commits();
        let snap = Snapshot::fetch(&url, &first, &first).unwrap();
        let text = std::fs::read_to_string(snap.path().join("agsync.yaml")).unwrap();
        assert_eq!(text, "version: 1\n");
        let got = git(&["rev-parse", "HEAD"], Some(snap.path())).unwrap();
        assert_eq!(got.trim(), first);
        let path = snap.path().to_path_buf();
        snap.close().unwrap();
        assert!(!path.exists());

        let snap = Snapshot::fetch(&url, "main", &head).unwrap();
        assert_eq!(snap.commit, head);
    }

    #[test]
    fn cached_snapshot_survives_close() {
        let (remote, url, _first, head) = remote_with_two_commits();
        let cache = remote.path().join(".cache");
        let snap = Snapshot::cached(&cache, &url, "main", &head).unwrap();
        assert_eq!(snap.commit, head);
        let path = snap.path().to_path_buf();
        snap.close().unwrap();
        let text = std::fs::read_to_string(path.join("agsync.yaml")).unwrap();
        assert_eq!(
            text,
            "version: 1
profiles: []
"
        );
        let again = Snapshot::cached(&cache, &url, "main", &head).unwrap();
        assert_eq!(again.path(), path);
    }

    #[test]
    fn git_runs_without_credential_prompts() {
        let seen = git(
            &[
                "-c",
                "alias.agsyncenv=!echo $GIT_TERMINAL_PROMPT $GCM_INTERACTIVE",
                "agsyncenv",
            ],
            None,
        )
        .unwrap();
        assert_eq!(seen.trim(), "0 never");
    }

    #[test]
    fn ssh_config_is_kept_once_read_and_a_failed_read_is_not() {
        let cache = ConfigCache::new();
        let reads = std::cell::Cell::new(0);
        let fail = || {
            reads.set(reads.get() + 1);
            Err(anyhow::anyhow!("falhou"))
        };
        let good = || {
            reads.set(reads.get() + 1);
            Ok((Some("my-ssh".to_string()), None))
        };
        assert_eq!(cache.get(fail), SshConfig::default());
        assert_eq!(cache.get(fail), SshConfig::default());
        assert_eq!(reads.get(), 2, "a failure is read again");
        assert_eq!(cache.get(good).0.as_deref(), Some("my-ssh"));
        assert_eq!(cache.get(fail).0.as_deref(), Some("my-ssh"), "kept");
        assert_eq!(reads.get(), 3, "a read that worked is not repeated");
    }

    #[test]
    fn ssh_config_comes_from_system_and_user_never_from_the_repo_of_the_cwd() {
        let tmp = TempDir::new("agsync-test").unwrap();
        let dir = tmp.path();
        let repo = dir.join("repo");
        std::fs::create_dir(&repo).unwrap();
        git(&["init", "-q"], Some(&repo)).unwrap();
        git(&["config", "core.sshCommand", "repo-ssh"], Some(&repo)).unwrap();
        git(&["config", "ssh.variant", "repo-variant"], Some(&repo)).unwrap();
        let system = dir.join("system");
        let global = dir.join("global");
        std::fs::write(
            &system,
            "[core]\n\tsshCommand = system-ssh\n[ssh]\n\tvariant = plink\n",
        )
        .unwrap();
        std::fs::write(&global, "[core]\n\tsshCommand = user-ssh\n").unwrap();
        let env = [
            ("GIT_CONFIG_SYSTEM", system.as_path()),
            ("GIT_CONFIG_GLOBAL", global.as_path()),
        ];
        let (command, variant) = config_ssh(&env, Some(&repo)).unwrap();
        assert_eq!(
            command.as_deref(),
            Some("user-ssh"),
            "the user wins over the system"
        );
        assert_eq!(
            variant.as_deref(),
            Some("plink"),
            "the repo's variant is not read"
        );
    }

    #[test]
    fn ssh_config_follows_the_include_of_the_user_config() {
        let tmp = TempDir::new("agsync-test").unwrap();
        let dir = tmp.path();
        let extra = dir.join("extra");
        std::fs::write(&extra, "[core]\n\tsshCommand = included-ssh\n").unwrap();
        let global = dir.join("global");
        let path = extra.to_string_lossy().replace('\\', "/");
        std::fs::write(&global, format!("[include]\n\tpath = {path}\n")).unwrap();
        let none = dir.join("does-not-exist");
        let env = [
            ("GIT_CONFIG_SYSTEM", none.as_path()),
            ("GIT_CONFIG_GLOBAL", global.as_path()),
        ];
        let (command, _) = config_ssh(&env, None).unwrap();
        assert_eq!(command.as_deref(), Some("included-ssh"));
    }

    #[test]
    fn a_missing_ssh_key_or_file_is_no_error_but_a_broken_config_is() {
        let tmp = TempDir::new("agsync-test").unwrap();
        let dir = tmp.path();
        let none = dir.join("does-not-exist");
        let empty = dir.join("empty");
        std::fs::write(&empty, "[user]\n\tname = x\n").unwrap();
        let missing = [
            ("GIT_CONFIG_SYSTEM", none.as_path()),
            ("GIT_CONFIG_GLOBAL", empty.as_path()),
        ];
        assert_eq!(config_ssh(&missing, None).unwrap(), SshConfig::default());
        let broken = dir.join("broken");
        std::fs::write(&broken, "[core\n\tsshCommand = x\n").unwrap();
        let bad = [
            ("GIT_CONFIG_SYSTEM", none.as_path()),
            ("GIT_CONFIG_GLOBAL", broken.as_path()),
        ];
        assert!(config_ssh(&bad, None).is_err());
    }

    #[test]
    fn resolver_asks_each_source_once_and_keeps_errors() {
        let asked = std::cell::Cell::new(0);
        let ask = |_: &str, git_ref: &str| {
            asked.set(asked.get() + 1);
            if git_ref == "bad" {
                anyhow::bail!("fonte fora do ar");
            }
            Ok(format!("sha-{git_ref}"))
        };
        let resolver = Resolver::default();
        assert_eq!(resolver.resolve_with("u", "main", ask).unwrap(), "sha-main");
        assert_eq!(resolver.resolve_with("u", "main", ask).unwrap(), "sha-main");
        assert_eq!(resolver.resolve_with("u", "dev", ask).unwrap(), "sha-dev");
        assert_eq!(resolver.resolve_with("v", "main", ask).unwrap(), "sha-main");
        assert_eq!(asked.get(), 3);

        for _ in 0..2 {
            let e = resolver.resolve_with("u", "bad", ask).unwrap_err();
            assert_eq!(format!("{e:#}"), "fonte fora do ar");
        }
        assert_eq!(asked.get(), 4);
    }

    #[test]
    fn prefetch_asks_in_parallel_up_to_the_limit_and_keeps_every_answer() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let running = AtomicUsize::new(0);
        let peak = AtomicUsize::new(0);
        let asked = AtomicUsize::new(0);
        let ask = |url: &str, _: &str| {
            asked.fetch_add(1, Ordering::SeqCst);
            let now = running.fetch_add(1, Ordering::SeqCst) + 1;
            peak.fetch_max(now, Ordering::SeqCst);
            std::thread::sleep(std::time::Duration::from_millis(40));
            running.fetch_sub(1, Ordering::SeqCst);
            if url == "u3" {
                anyhow::bail!("fonte fora do ar");
            }
            Ok(format!("sha-{url}"))
        };
        let mut pairs: Vec<(String, String)> = (0..6)
            .map(|i| (format!("u{i}"), "main".to_string()))
            .collect();
        pairs.push(("u0".to_string(), "main".to_string()));

        let resolver = Resolver::default();
        resolver.prefetch_with(&pairs, 3, ask);
        assert_eq!(asked.load(Ordering::SeqCst), 6, "each pair once");
        assert!(peak.load(Ordering::SeqCst) > 1, "not in parallel");
        assert!(peak.load(Ordering::SeqCst) <= 3, "over the limit");

        let never = |_: &str, _: &str| -> anyhow::Result<String> { panic!("asked again") };
        assert_eq!(
            resolver.resolve_with("u2", "main", never).unwrap(),
            "sha-u2"
        );
        let e = resolver.resolve_with("u3", "main", never).unwrap_err();
        assert_eq!(format!("{e:#}"), "fonte fora do ar");
    }

    #[test]
    fn batch_mode_is_appended_to_the_users_ssh_command() {
        let text = |t: &str| Some(t.to_string());
        let user = SshSetup {
            env_command: text("ssh -i ~/.ssh/k"),
            env_program: true,
            command: text("myssh"),
            ..SshSetup::default()
        };
        assert_eq!(
            user.batch().unwrap(),
            "ssh -i ~/.ssh/k -o BatchMode=yes -o ConnectTimeout=30 -o ServerAliveInterval=15"
        );
        let config = SshSetup {
            command: text("myssh\n"),
            ..SshSetup::default()
        };
        assert_eq!(
            config.batch().unwrap(),
            "myssh -o BatchMode=yes -o ConnectTimeout=30 -o ServerAliveInterval=15"
        );
        let empty = SshSetup {
            env_command: text(""),
            ..SshSetup::default()
        };
        assert_eq!(
            empty.batch().unwrap(),
            "ssh -o BatchMode=yes -o ConnectTimeout=30 -o ServerAliveInterval=15"
        );
        let program = SshSetup {
            env_program: true,
            command: text("myssh"),
            ..SshSetup::default()
        };
        assert!(program.batch().is_none());
    }

    #[test]
    fn batch_mode_skips_ssh_that_is_not_openssh() {
        let text = |t: &str| Some(t.to_string());
        let with = |command: &str, variant: Option<&str>| SshSetup {
            command: text(command),
            variant: variant.map(String::from),
            ..SshSetup::default()
        };
        assert!(with("plink -batch", None).batch().is_none());
        assert!(
            with("\"C:\\Program Files\\PuTTY\\PLINK.EXE\"", None)
                .batch()
                .is_none()
        );
        assert!(with("/usr/bin/tortoiseplink", None).batch().is_none());
        assert!(with("myssh", Some("putty")).batch().is_none());
        assert!(with("myssh", Some("simple")).batch().is_none());
        assert!(with("plink", Some("ssh")).batch().is_some());
        assert!(with("ssh", Some("auto")).batch().is_some());
        let env = SshSetup {
            env_variant: text("plink"),
            variant: text("ssh"),
            ..SshSetup::default()
        };
        assert!(env.batch().is_none());
    }

    #[test]
    fn ssh_without_agent_fails_fast_with_hint() {
        let tmp = TempDir::new("agsync-test").unwrap();
        let dir = tmp.path();
        let mark = dir.join("prompted").to_string_lossy().replace('\\', "/");
        let fake = dir.join("fake-ssh");
        let script = format!(
            "case \"$*\" in *BatchMode=yes*) echo 'git@h: Permission denied (publickey).' >&2; exit 255;; esac\ntouch '{mark}'\nexit 1\n"
        );
        std::fs::write(&fake, script).unwrap();
        let fake_text = fake.to_string_lossy().replace('\\', "/");
        git(&["init", "-q"], Some(dir)).unwrap();
        git(
            &["config", "core.sshCommand", &format!("sh '{fake_text}'")],
            Some(dir),
        )
        .unwrap();
        let args = ["ls-remote", "ssh://git@agsync.invalid/x.git"];
        let ssh = SshSetup {
            env_command: None,
            env_program: false,
            env_variant: None,
            ..SshSetup::read(Some(dir))
        };
        let error = network_with(&args, Some(dir), &ssh)
            .unwrap_err()
            .to_string();
        assert!(error.contains("Permission denied (publickey)"), "{error}");
        assert_eq!(error.matches("ssh-add").count(), 1, "{error}");
        assert!(error.contains("cadastrada no servidor"), "{error}");
        assert!(!dir.join("prompted").exists());
    }

    #[test]
    fn refuses_url_or_ref_read_as_option() {
        let tmp = TempDir::new("agsync-test").unwrap();
        let mark = tmp.path().join("ran");
        let mark_text = mark.to_string_lossy().replace('\\', "/");
        let evil = format!("--upload-pack=touch '{mark_text}'");
        let full = "a".repeat(40);
        let errors = [
            resolve(&evil, "main").unwrap_err(),
            resolve(&evil, &full).unwrap_err(),
            ls_remote(&evil, "main").unwrap_err(),
            checkout(&evil, "main", &full, &tmp.path().join("co")).unwrap_err(),
            Snapshot::fetch(&evil, "main", &full).unwrap_err(),
            Snapshot::cached(&tmp.path().join("cache"), &evil, "main", &full).unwrap_err(),
            resolve("https://x/r.git", "--upload-pack=x").unwrap_err(),
        ];
        for e in errors {
            assert!(e.to_string().contains("começa com -"), "{e}");
        }
        assert!(!mark.exists());
        assert!(!tmp.path().join("co").exists());
        assert!(!tmp.path().join("cache").exists());
    }

    #[test]
    fn options_after_end_of_options_are_urls() {
        let tmp = TempDir::new("agsync-test").unwrap();
        let mark = tmp.path().join("ran");
        let mark_text = mark.to_string_lossy().replace('\\', "/");
        let evil = format!("--upload-pack=touch '{mark_text}'");
        let args = ["ls-remote", "--end-of-options", &evil, "main"];
        assert!(network(&args, Some(tmp.path())).is_err());
        assert!(!mark.exists());
    }

    #[test]
    fn network_calls_turn_off_the_ext_transport() {
        let seen = network(
            &[
                "-c",
                "alias.agsyncext=!git config protocol.ext.allow",
                "agsyncext",
            ],
            None,
        )
        .unwrap();
        assert_eq!(seen.trim(), "never");
    }

    #[test]
    fn a_network_call_without_cwd_does_not_run_in_the_repo_agsync_runs_in() {
        // The tests run inside the checkout of agsync: a plain call sees that repo.
        let inside = "!git rev-parse --is-inside-work-tree 2>/dev/null || echo outside";
        if git(&["rev-parse", "--is-inside-work-tree"], None).is_err() {
            return;
        }
        let alias = format!("alias.agsyncwhere={inside}");
        let plain = git(&["-c", &alias, "agsyncwhere"], None).unwrap();
        assert_eq!(
            plain.trim(),
            "true",
            "precondition: the process is in a repo"
        );
        let seen = network(&["-c", &alias, "agsyncwhere"], None).unwrap();
        assert_eq!(seen.trim(), "outside");
    }

    #[test]
    fn network_calls_give_up_on_a_stalled_http_transfer() {
        let seen = network(
            &[
                "-c",
                "alias.agsyncslow=!git config http.lowSpeedLimit && git config http.lowSpeedTime",
                "agsyncslow",
            ],
            None,
        )
        .unwrap();
        assert_eq!(seen.split_whitespace().collect::<Vec<_>>(), ["1", "60"]);
    }

    #[test]
    fn a_network_timeout_says_the_remote_did_not_answer() {
        let tmp = TempDir::new("agsync-test").unwrap();
        let dir = tmp.path();
        let fake = dir.join("fake-ssh");
        let script = "echo 'ssh: connect to host h port 22: Connection timed out' >&2\nexit 255\n";
        std::fs::write(&fake, script).unwrap();
        let fake_text = fake.to_string_lossy().replace('\\', "/");
        let ssh = SshSetup {
            env_command: Some(format!("sh '{fake_text}'")),
            ..SshSetup::default()
        };
        let args = ["ls-remote", "ssh://git@agsync.invalid/x.git"];
        let error = network_with(&args, Some(dir), &ssh)
            .unwrap_err()
            .to_string();
        assert!(error.contains("Connection timed out"), "{error}");
        assert_eq!(error.matches("tempo esgotado").count(), 1, "{error}");
        assert!(crate::doctor::hint(&error).is_none(), "{error}");
    }

    #[test]
    fn timeout_hint_knows_git_and_ssh_timeouts() {
        let timeouts = [
            "fatal: unable to access 'https://h/x/': Operation too slow. Less than 1000 bytes/sec transferred the last 60 seconds",
            "error: RPC failed; curl 28 Operation timed out",
            "ssh: connect to host h port 22: Operation timed out",
            "Connection timed out during banner exchange",
            "Timeout, server h not responding.",
        ];
        for text in timeouts {
            assert!(timeout_hint(text).is_some(), "{text}");
        }
        assert!(timeout_hint("git@h: Permission denied (publickey).").is_none());
        assert!(timeout_hint("fatal: repository 'https://h/x/' not found").is_none());
    }

    #[test]
    fn clone_fallback_checks_head() {
        let (_remote, url, first, head) = remote_with_two_commits();
        let tmp = TempDir::new("agsync-test").unwrap();
        clone_ref(&url, "main", &head, &tmp.path().join("ok")).unwrap();
        let moved = clone_ref(&url, "main", &first, &tmp.path().join("moved"))
            .unwrap_err()
            .to_string();
        assert!(moved.contains("rode o comando de novo"), "{moved}");
    }
}
