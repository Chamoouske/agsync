/**
 * `StatusView` of `agsync_core::report`, as the `status` command serializes it.
 * @typedef {object} StatusView
 * @property {string} repo
 * @property {string} git_ref
 * @property {string[]} profiles
 * @property {string | null} applied
 * @property {string} remote
 * @property {AgentChanges[]} agents
 * @property {BuildView[]} builds
 * @property {string[]} warnings
 * @property {string[]} skipped
 */

/**
 * @typedef {object} AgentChanges
 * @property {string} agent
 * @property {ChangeView[]} changes
 */

/**
 * @typedef {object} ChangeView
 * @property {"mcp" | "skill" | "plugin"} kind
 * @property {string} name
 * @property {"add" | "update" | "overwrite" | "secret_changed" | "adopt" | "conflict" | "remove" | "forget" | "keep"} action
 * @property {string | null} detail
 * @property {string | null} origin
 */

/**
 * @typedef {object} BuildView
 * @property {string} name
 * @property {string} repo
 * @property {string} git_ref
 * @property {string} sha
 * @property {string[]} commands
 * @property {string} commands_digest
 * @property {string | null} origin
 */

/**
 * One step of an apply, as `agsync_core::apply::Event` serializes it.
 * @typedef {{ event: "build_started", name: string, sha: string }
 *   | { event: "build_done", name: string }
 *   | { event: "build_failed", name: string, error: string }
 *   | { event: "backup_failed", agent: string, error: string }
 *   | { event: "written", agent: string, kind: string, name: string, action: ChangeView["action"] }
 *   | { event: "item_failed", agent: string, kind: string, name: string, error: string }
 *   | { event: "state_save_failed", error: string }
 *   | { event: "cleaned", count: number }
 *   | { event: "cleanup_failed", error: string }} ApplyEvent
 */

/**
 * `PanelView` of `agsync_core::panel`, as the `panel` command returns it: the local files of this machine
 * (no network), read into one value.
 * @typedef {object} PanelView
 * @property {boolean} configured false without a machine.toml: first use
 * @property {PanelRepo | null} repo
 * @property {PanelAgent[]} agents
 * @property {PanelItem[]} items
 * @property {PanelPending | null} pending what the last check found
 * @property {number} changes
 * @property {number} manual
 */

/**
 * @typedef {object} PanelRepo
 * @property {string} repo
 * @property {string} git_ref
 * @property {string[]} profiles
 * @property {string | null} applied commit of the last apply
 * @property {string | null} applied_at UTC time state.json was last written
 * @property {string | null} remote newest commit a check saw
 * @property {string | null} checked_at UTC time of the last line of check.log
 * @property {number} check_interval_minutes
 */

/**
 * @typedef {object} PanelAgent
 * @property {string} name
 * @property {boolean} detected
 * @property {string | null} reason
 */

/**
 * @typedef {object} PanelItem
 * @property {string} name
 * @property {"mcp" | "skill" | "plugin"} kind
 * @property {string[]} agents
 * @property {"up_to_date" | "new" | "changed" | "removed" | "manual" | "skipped"} status
 * @property {string | null} reason
 */

/**
 * `pending.json`: changes the last check found, or an agsync.yaml that does not validate.
 * @typedef {{ commit: string, checked_at: string, sources: unknown[] } & (
 *   { kind: "changes", agents: Record<string, { added: string[], changed: string[], removed: string[], conflicts: string[] }>, builds: { name: string, repo: string, sha: string }[] }
 *   | { kind: "invalid", line: number | null, reason: string }
 * )} PanelPending
 */

/**
 * `Applied` of `agsync_core::apply`, as the `apply` command returns it.
 * @typedef {object} Applied
 * @property {{ agents: AgentChanges[], builds: BuildView[], warnings: string[] }} plan
 * @property {string[]} skipped
 * @property {boolean} imported_build
 * @property {boolean} pending
 * @property {boolean} confirmed
 * @property {ApplyEvent[]} events every step, in order; the same ones `onEvent` got
 * @property {number} failures builds, backups and items that failed; the rest was applied
 * @property {boolean} mcp_written
 * @property {string[]} hints
 */

/**
 * What the test of the repo found, as `agsync_core::init::Probe` serializes it: whether the repo
 * answers and, when it does, what its agsync.yaml is.
 * @typedef {object} InitProbe
 * @property {{ status: "reachable", commit: string } | { status: "unreachable", reason: string, hint: string | null }} access
 * @property {{ status: "valid", profiles: string[], silent_update: boolean } | { status: "invalid", reason: string } | null} yaml
 */

/**
 * What `init_schedule` and `reinstall_schedule` say of the periodic check, as `agsync_core::init::Scheduling` serializes it.
 * @typedef {{ status: "scheduled", exe: string, minutes: number, notes: string[] } | { status: "failed", reason: string }} InitSchedule
 */

/**
 * What the app can do about a check: reinstall the schedule, or set the secret the check names.
 * @typedef {"schedule" | { secret: string }} DoctorFix
 */

/**
 * `Report` of `agsync_core::doctor`: one line per check. `fix` names what the app can do about it.
 * @typedef {object} DoctorReport
 * @property {{ level: "ok" | "info" | "warn" | "problem", text: string, fix?: DoctorFix }[]} checks
 * @property {boolean} complete false when the doctor stopped before the end
 * @property {string | null} error
 */

/**
 * The `health` command: the doctor with its texts redacted, and when it ran.
 * @typedef {object} Health
 * @property {DoctorReport} report
 * @property {boolean} schedule_checked false when there was no CLI to judge the schedule against
 * @property {string} ran_at UTC time, `YYYY-MM-DDTHH:MM:SSZ`
 */

/**
 * The `secrets` command: the names of this machine's secrets and where each comes from. Never a value.
 * @typedef {object} SecretsTable
 * @property {string} file where `secrets.env` is
 * @property {SecretRow[]} rows
 * @property {boolean} references_read the applied agsync.yaml was read, so `used_by` is filled
 */

/**
 * @typedef {object} SecretRow
 * @property {string} name
 * @property {"file" | "env" | "missing"} source
 * @property {boolean} in_file `secrets.env` has a value for it, so setting it again replaces that value
 * @property {string[]} used_by what asks for it, as `mcp context7`
 */

/**
 * The `reinstall_schedule` command: what registering did, and the doctor run right after it.
 * @typedef {object} Reinstalled
 * @property {InitSchedule} scheduling
 * @property {Health} health
 */

/**
 * `HistoryView` of `agsync_core::history`, as the `history` command returns it: local files
 * only, no network.
 * @typedef {object} HistoryView
 * @property {boolean} configured false without a machine.toml
 * @property {HistoryCommit | null} current commit of the last apply without failures
 * @property {HistoryCommit | null} previous the commit `agsync rollback` goes back to; the current one after a partial apply
 * @property {number} items items agsync manages on this machine now (after an apply with failures, what it wrote too)
 * @property {number} agents agents with at least one of them
 * @property {string} backups_dir
 * @property {HistoryBackup[]} backups newest first, at most 50
 * @property {number} backups_total backups in the folder
 * @property {{ at: string | null, text: string, level: "info" | "pending" | "error" }[]} checks lines of check.log, newest first
 */

/**
 * @typedef {object} HistoryCommit
 * @property {string} sha
 * @property {string | null} committed_at git date of the commit, UTC; null when the snapshot cache has none
 */

/**
 * @typedef {object} HistoryBackup
 * @property {string} name its name in the backups folder: what `show_backup` takes
 * @property {string} file what was backed up, as `claude.json` or `skill review`
 * @property {string | null} agent
 * @property {string | null} taken_at UTC
 * @property {boolean} folder
 */

/**
 * @typedef {"up_to_date" | "pending" | "update" | "problem"} TrayIcon
 */

/**
 * `TrayView` of the app (src/tray.rs), as the `tray` command returns it: what the tray icon and
 * its menu show, read from machine.toml, pending.json and the version the app's updater found.
 * @typedef {object} TrayView
 * @property {boolean} configured false without a machine.toml
 * @property {TrayIcon} icon
 * @property {string} title the header of the menu, as "3 mudanças pendentes (8b41d07)"
 * @property {string | null} repo "repo · ref", with no user nor password in the URL
 * @property {{ id: "review" | "setup" | "health" | "panel" | "update" | "quit", label: string }[]} items the menu, in order
 * @property {string} current version of agsync now
 * @property {string | null} newer newer release found by the app's updater
 * @property {boolean} scoop Scoop installed the CLI: the update is `scoop update agsync`
 * @property {boolean} installer the app's installer shipped the CLI: the update is the app's new installer
 * @property {boolean} app_update the app updates itself with `update_app` (Windows installers, AppImage)
 */

/**
 * A step of `update_app`, sent as it happens: bytes of the new app downloaded (`total` is null
 * when the server does not say), then the install, after which the app quits and reopens.
 * @typedef {{ kind: "downloading", downloaded: number, total: number | null } | { kind: "installing" }} UpdateStep
 */

/**
 * Runs a Tauri command, or its mock when the page is open in a plain browser.
 *
 * A command that has not answered after `SLOW_MS` calls `options.onSlow`, so the screen can say
 * it is still reading; after `TIMEOUT_MS` the call rejects with a `TimeoutError` and the failure
 * goes to the app log. The command itself keeps running, because the app cannot stop it, and
 * the same call asked again joins it instead of starting a second one: the answer that arrives
 * late is not thrown away. `apply` has no deadline, as a build can take as long as it takes.
 * @param {string} command
 * @param {Record<string, unknown>} [args]
 * @param {(event: ApplyEvent) => void} [onEvent] steps of the command as they happen
 * @param {{ onSlow?: () => void, slowMs?: number, timeoutMs?: number }} [options] the two times
 *   default to `SLOW_MS` and `TIMEOUT_MS`; tests shorten them
 * @returns {Promise<any>}
 */
export async function invoke(command, args, onEvent, options = {}) {
  if (NO_DEADLINE.has(command)) {
    return run(command, args, onEvent);
  }
  const key = `${command} ${JSON.stringify(args ?? null)}`;
  let call = inflight.get(key);
  if (!call) {
    call = run(command, args, onEvent);
    inflight.set(key, call);
    const done = () => inflight.delete(key);
    call.then(done, done);
  }
  const timeoutMs = options.timeoutMs ?? TIMEOUT_MS;
  const slow = options.onSlow ? setTimeout(options.onSlow, options.slowMs ?? SLOW_MS) : 0;
  try {
    return await withTimeout(call, timeoutMs, `${LABELS[command] ?? command} não respondeu em ${Math.round(timeoutMs / 1000)} s`);
  } catch (error) {
    if (error instanceof TimeoutError) {
      logFailure("ipc", error.message);
    }
    throw error;
  } finally {
    clearTimeout(slow);
  }
}

/**
 * Commands that are not given up on: an apply can take as long as its builds do, and
 * `update_cli` and `update_app` as long as the download. `secret_set`
 * is here for another reason: its arguments hold a secret, and a call that waits under a key made
 * of its arguments (below) would keep it in a map.
 */
const NO_DEADLINE = new Set(["apply", "rollback", "secret_set", "update_cli", "update_app"]);

/** What a command is called in a message to a person. */
const LABELS = {
  status: "A leitura do plano",
  rollback_plan: "A leitura do plano do rollback",
  rollback: "O rollback",
  panel: "A leitura do estado",
  check_now: "A verificação",
  init_test: "O teste do acesso ao repo",
  init_save: "A gravação da configuração",
  init_schedule: "O agendamento do check",
  init_shells: "A busca dos perfis de shell",
  init_hook: "A instalação do hook de shell",
  health: "O diagnóstico",
  secrets: "A leitura dos segredos",
  secret_set: "A gravação do segredo",
  reinstall_schedule: "A reinstalação do agendamento",
  open_logs: "A abertura do log",
  history: "A leitura do histórico",
  show_backup: "A abertura do backup",
  open_backups: "A abertura da pasta de backups",
  tray: "A leitura da bandeja",
  autostart: "A leitura de Iniciar com o sistema",
  autostart_set: "A troca de Iniciar com o sistema",
};

/** Calls still running, by command and arguments, so asking again joins them. */
const inflight = new Map();

/**
 * Milliseconds a command has before it is given up on: five minutes, for the first read of a
 * repo that has to be cloned, with its imports and sources, on a slow line. `?timeout=<ms>`
 * shortens it, to see the failure without waiting (browser mode and tests).
 */
export const TIMEOUT_MS = Number(new URLSearchParams(globalThis.location?.search).get("timeout")) || 300_000;

/** After this long the screen says it is still reading: 15 s, or half the deadline if shorter. */
export const SLOW_MS = Math.min(15_000, Math.floor(TIMEOUT_MS / 2));

export class TimeoutError extends Error {
  constructor(message) {
    super(message);
    this.name = "TimeoutError";
  }
}

/**
 * `promise`, or a `TimeoutError` with `message` if it takes longer than `ms`. The promise is
 * left running; whoever asks again can still use its answer.
 * @template T
 * @param {Promise<T>} promise
 * @param {number} ms
 * @param {string} message
 * @returns {Promise<T>}
 */
export function withTimeout(promise, ms, message) {
  return new Promise((resolve, reject) => {
    const timer = setTimeout(() => reject(new TimeoutError(message)), ms);
    promise.then(
      (value) => {
        clearTimeout(timer);
        resolve(value);
      },
      (error) => {
        clearTimeout(timer);
        reject(error);
      },
    );
  });
}

async function run(command, args, onEvent) {
  if (window.__TAURI__) {
    const { core } = window.__TAURI__;
    if (onEvent) {
      const channel = new core.Channel();
      channel.onmessage = onEvent;
      return core.invoke(command, { ...args, onEvent: channel });
    }
    return core.invoke(command, args);
  }
  const { mock } = await import("./mock.js");
  return mock(command, args, onEvent);
}

/**
 * Tells the app log about a failure of the window. Best effort: it never throws, and in a
 * plain browser there is no log, only the console.
 * @param {string} source where it came from: `erro`, `promessa`, `ipc`, `tela`
 * @param {string} message
 * @param {string} [stack]
 */
export function logFailure(source, message, stack = "") {
  try {
    if (window.__TAURI__) {
      window.__TAURI__.core.invoke("log_ui_error", { source, message, stack: stack || null }).catch(() => {});
    } else {
      console.error(`[agsync] ${source}: ${message}`);
    }
  } catch {
    // The failure was already shown; losing its log line must not make a second one.
  }
}
