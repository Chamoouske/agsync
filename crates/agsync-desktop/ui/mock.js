/**
 * Sample answers of the Tauri commands, for the frontend in a plain browser.
 *
 * `?estado=` picks what the screens show, like the prototype's Normal/Vazio/Carregando/Erro
 * buttons: `normal` (the default), `vazio` (nothing to change), `lento` (each answer takes
 * five seconds), `erro` (every read fails), `erro-uma-vez` (the first read fails) and
 * `falha` (the first apply fails on one item, and the plan then shows it pending at the commit
 * already applied, as after a real partial apply; the next apply works) and `build-mudou`
 * (the apply refuses: a build moved since the review), `comandos-mudaram` (the apply refuses:
 * a build's commands changed since the review), `travado` (a read never answers: with
 * `&timeout=2000` the screen gives up after 2 s) and `excecao` (the apply answers something the
 * screen cannot draw: an exception outside the screens' own error handling).
 *
 * The panel has its own: `vazio` is a machine with no machine.toml, `em-dia` has nothing pending,
 * `invalido` has an agsync.yaml that does not validate, `nunca` has never applied nor checked,
 * `ocupado` answers that another agsync holds the lock when asked to check, and `inacessivel`
 * answers that the remote could not be reached. First use is the `vazio` one: the assistant tests
 * the repo by what the url says (`inacessivel` in it: the repo cannot be reached; `invalido`: its
 * agsync.yaml does not validate; `lento`: it takes 20 s; `erro`: the test itself fails;
 * `falha-ao-salvar`: the save fails), and saving the machine makes the panel configured. What it shows
 * follows the plan of the review screen: after an apply there, the panel is up to date.
 */
const scenario = new URLSearchParams(globalThis.location?.search).get("estado") ?? "normal";

const remote = "8d41e07a1b2c3d4e5f60718293a4b5c6d7e8f901";
const applied = "3f2a9c1d2e3f4a5b6c7d8e9f0a1b2c3d4e5f6a7b";

/** @type {import("./ipc.js").StatusView} */
const status = {
  repo: "git@github.com:exemplo/agsync-config.git",
  git_ref: "main",
  profiles: ["base", "trabalho"],
  applied,
  remote,
  agents: [
    {
      agent: "claude",
      changes: [
        { kind: "mcp", name: "github", action: "add", detail: "npx -y @modelcontextprotocol/server-github", origin: null },
        { kind: "mcp", name: "linear", action: "add", detail: "node ~/.agsync/sources/linear/dist/index.js", origin: "imports.mcps git@github.com:exemplo/time.git@main" },
        { kind: "mcp", name: "busca-antiga", action: "remove", detail: null, origin: null },
        { kind: "skill", name: "review", action: "update", detail: null, origin: null },
        { kind: "skill", name: "commit", action: "add", detail: null, origin: null },
      ],
    },
    {
      agent: "codex",
      changes: [
        { kind: "plugin", name: "linear", action: "conflict", detail: null, origin: "imports.plugins git@github.com:exemplo/time.git@main" },
      ],
    },
  ],
  builds: [
    {
      name: "linear",
      repo: "https://github.com/exemplo/linear-plugin.git",
      git_ref: "v1.2.0",
      sha: "a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f8a9b0",
      commands: ["npm ci", "npm run build"],
      commands_digest: "5d1c0a7e",
      origin: "imports.mcps git@github.com:exemplo/time.git@main",
    },
  ],
  warnings: ["plugin linear (git@github.com:exemplo/time.git) tambem esta em mcps para claude; pode duplicar no agente"],
  skipped: ["antigravity: agy não encontrado no PATH"],
};

/** Items already written by an apply of this page, so a new plan no longer lists them. */
const done = new Set();
let failedOnce = false;
/** An apply that ended with failures: the core records the commit as applied anyway. */
let partial = false;
let reads = 0;

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
const key = (agent, change) => `${agent}/${change.kind}/${change.name}`;

/** The plan as `status` answers it, with `adopt` and the items already applied. */
function planFor(adopt) {
  const plan = structuredClone(status);
  for (const agent of plan.agents) {
    agent.changes = agent.changes
      .filter((c) => !done.has(key(agent.agent, c)))
      .map((c) => (adopt && c.action === "conflict" ? { ...c, action: "adopt", detail: "linear@exemplo" } : c));
  }
  if (done.has("claude/mcp/linear")) {
    plan.builds = [];
  }
  if (partial) {
    plan.applied = plan.remote;
  }
  if (scenario === "vazio") {
    plan.agents.forEach((a) => (a.changes = []));
    plan.builds = [];
    plan.applied = plan.remote;
  }
  return plan;
}

async function read(args) {
  reads += 1;
  if (scenario === "lento") {
    await sleep(5000);
  }
  if (scenario === "travado") {
    await new Promise(() => {});
  }
  if (scenario === "erro" || (scenario === "erro-uma-vez" && reads <= 1)) {
    throw new Error("git ls-remote git@github.com:exemplo/agsync-config.git: Permission denied (publickey).");
  }
  return planFor(Boolean(args?.adopt));
}

async function apply(args, onEvent) {
  if (scenario === "lento") {
    await sleep(5000);
  }
  if (args.reviewed !== remote) {
    throw new Error(`o repo mudou desde a revisao (${args.reviewed.slice(0, 7)} -> ${remote.slice(0, 7)}): nada foi aplicado; revise de novo`);
  }
  const plan = planFor(Boolean(args.adopt));
  for (const build of plan.builds) {
    const seen = (args.reviewedBuilds ?? []).find((r) => r.name === build.name);
    if (scenario === "build-mudou" || (seen && seen.sha !== build.sha)) {
      throw new Error(`o build ${build.name} mudou desde a revisao (${build.sha.slice(0, 7)} -> 9f8e7d6): nada foi aplicado; revise de novo`);
    }
    if (!seen) {
      throw new Error(`o build ${build.name} nao estava na revisao: nada foi aplicado; revise de novo`);
    }
    if (scenario === "comandos-mudaram" || seen.commands_digest !== build.commands_digest) {
      throw new Error(`os comandos do build ${build.name} mudaram desde a revisao: nada foi aplicado; revise de novo`);
    }
  }
  if (plan.builds.length > 0 && !args.thirdParty) {
    throw new Error("1 build executa codigo de terceiros e nao foi confirmado: nada foi aplicado");
  }
  const events = [];
  const emit = async (event) => {
    events.push(event);
    onEvent?.(event);
    await sleep(350);
  };
  for (const build of plan.builds) {
    await emit({ event: "build_started", name: build.name, sha: build.sha.slice(0, 7) });
    await emit({ event: "build_done", name: build.name });
  }
  let failures = 0;
  let mcpWritten = false;
  for (const agent of plan.agents) {
    for (const change of agent.changes) {
      if (change.action === "conflict") {
        continue;
      }
      if (scenario === "falha" && !failedOnce && change.name === "review") {
        failedOnce = true;
        failures += 1;
        await emit({ event: "item_failed", agent: agent.agent, kind: change.kind, name: change.name, error: "copiar skill review: Acesso negado. (os error 5)" });
        continue;
      }
      done.add(key(agent.agent, change));
      mcpWritten ||= change.kind === "mcp";
      await emit({ event: "written", agent: agent.agent, kind: change.kind, name: change.name, action: change.action });
    }
  }
  partial = failures > 0;
  if (failures === 0) {
    await emit({ event: "cleaned", count: 2 });
  }
  return {
    plan: { agents: plan.agents, builds: plan.builds, warnings: plan.warnings },
    skipped: plan.skipped,
    imported_build: plan.builds.some((b) => b.origin),
    pending: true,
    confirmed: true,
    events,
    failures,
    mcp_written: mcpWritten,
    hints: mcpWritten ? ["claude: reinicie o Claude Code e confira com /mcp."] : [],
    // "excecao": an answer without its events, which the result screen cannot draw.
    ...(scenario === "excecao" ? { events: null } : {}),
  };
}

let panelReads = 0;
/** When the last check ran: twelve minutes ago, until the user checks. */
let checkedAt = Date.now() - 12 * 60_000;
/** When the last apply wrote state.json: a day ago, fixed, so two reads of the same state are equal. */
const appliedAt = new Date(Date.now() - 26 * 3_600_000).toISOString().replace(/.d+Z$/, "Z");
const iso = (ms) => new Date(ms).toISOString().replace(/\.\d+Z$/, "Z");

const upToDate = [
  { name: "filesystem", kind: "mcp", agents: ["claude", "codex", "opencode"], status: "up_to_date", reason: null },
  { name: "grug-brain-code", kind: "skill", agents: ["claude", "codex", "opencode"], status: "up_to_date", reason: null },
  { name: "filesystem", kind: "mcp", agents: ["hermes"], status: "skipped", reason: "hermes não encontrado no PATH" },
  { name: "grug-brain-code", kind: "skill", agents: ["antigravity"], status: "skipped", reason: "agy não encontrado no PATH" },
];

const agents = [
  { name: "claude", detected: true, reason: null },
  { name: "codex", detected: true, reason: null },
  { name: "opencode", detected: true, reason: null },
  { name: "hermes", detected: false, reason: "hermes não encontrado no PATH" },
  { name: "antigravity", detected: false, reason: "agy não encontrado no PATH" },
];

const asStatus = { add: "new", adopt: "new", update: "changed", overwrite: "changed", secret_changed: "changed", remove: "removed", forget: "removed", conflict: "manual" };

/** The panel as the local files of this machine would say it. */
async function panel() {
  panelReads += 1;
  if (scenario === "lento") {
    await sleep(5000);
  }
  if (scenario === "travado") {
    await new Promise(() => {});
  }
  if (scenario === "erro" || (scenario === "erro-uma-vez" && panelReads <= 1)) {
    throw new Error("ler machine.toml: expected an equals sign after a key (linha 2)");
  }
  if (scenario === "vazio" && !machineSaved) {
    return { configured: false, repo: null, agents, items: [], pending: null, changes: 0, manual: 0 };
  }
  const plan = planFor(false);
  const items = [...upToDate];
  const counts = { changes: 0, manual: 0 };
  const summaries = {};
  for (const agent of plan.agents) {
    const sum = { added: [], changed: [], removed: [], conflicts: [] };
    for (const change of agent.changes) {
      items.push({ name: change.name, kind: change.kind, agents: [agent.agent], status: asStatus[change.action], reason: null });
      const key = `${change.kind} ${change.name}`;
      const bucket = { new: sum.added, changed: sum.changed, removed: sum.removed, manual: sum.conflicts }[asStatus[change.action]];
      bucket.push(key);
      counts[change.action === "conflict" ? "manual" : "changes"] += 1;
    }
    if (agent.changes.length > 0) {
      summaries[agent.agent] = sum;
    }
  }
  const never = scenario === "nunca";
  const invalid = scenario === "invalido";
  const pending = invalid
    ? { commit: remote, checked_at: iso(checkedAt), sources: [], kind: "invalid", line: 4, reason: "agsync.yaml linha 4: mcp 'context7': url e command juntos" }
    : counts.changes + counts.manual > 0 && scenario !== "em-dia" && !never
      ? { commit: remote, checked_at: iso(checkedAt), sources: [], kind: "changes", agents: summaries, builds: plan.builds.map((b) => ({ name: b.name, repo: b.repo, sha: b.sha })) }
      : null;
  const shown = scenario === "em-dia" || never ? { changes: 0, manual: 0 } : counts;
  return {
    configured: true,
    repo: {
      repo: status.repo,
      git_ref: status.git_ref,
      profiles: status.profiles,
      applied: never ? null : applied,
      applied_at: never ? null : appliedAt,
      remote: never ? null : remote,
      checked_at: never ? null : iso(checkedAt),
      check_interval_minutes: 15,
    },
    agents,
    items: scenario === "em-dia" || invalid ? [...upToDate, ...items.filter((i) => !upToDate.includes(i) && i.status === "up_to_date")] : never ? [] : items,
    pending,
    changes: invalid ? 0 : shown.changes,
    manual: invalid ? 0 : shown.manual,
  };
}

/** The assistant saved a machine.toml: the panel is no longer empty. */
let machineSaved = false;

/** The test of the repo of the first-use assistant, by what the url says. */
async function initTest({ url }) {
  if (/lento/.test(url)) {
    await sleep(20_000);
  }
  if (/erro/.test(url)) {
    throw new Error("sondar o repo: o app não conseguiu abrir o git");
  }
  await sleep(900);
  if (/inacessivel/.test(url)) {
    return {
      access: {
        status: "unreachable",
        reason: `git ls-remote falhou: git@github.com: Permission denied (publickey).`,
        hint: "erro de autenticacao: o agsync roda o git sem prompt de senha, entao a credencial precisa ja estar salva: use chave SSH carregada no ssh-agent; teste com `git ls-remote <url>`",
      },
      yaml: null,
    };
  }
  const access = { status: "reachable", commit: remote };
  if (/invalido/.test(url)) {
    return { access, yaml: { status: "invalid", reason: "agsync.yaml linha 4: mcp 'context7': url e command juntos" } };
  }
  return { access, yaml: { status: "valid", profiles: status.profiles, silent_update: false } };
}

/** The url the assistant saved: the later steps answer by what it says, as the test does. */
let savedUrl = "";

async function initSave({ url }) {
  savedUrl = url;
  if (/falha-ao-salvar/.test(url)) {
    throw new Error("gravar machine.toml: acesso negado");
  }
  await sleep(300);
  machineSaved = true;
}

/** Step 3: the check is registered; `sem-agendador` in the url makes it fail, as a denied task would. */
async function initSchedule() {
  await sleep(700);
  if (/sem-agendador/.test(savedUrl)) {
    return { status: "failed", reason: "schtasks /Create: acesso negado" };
  }
  return { status: "scheduled", exe: "/opt/agsync/agsync", minutes: 15, notes: [] };
}

/** Step 4: the shells with a profile; `sem-shells` in the url leaves none. */
async function initShells() {
  await sleep(300);
  if (/sem-shells/.test(savedUrl)) {
    return [];
  }
  const backups = "~/.local/share/agsync/backups";
  return [
    { shell: "PowerShell 7", profile: "~/Documents/PowerShell/profile.ps1", backups, hooked: false },
    { shell: "bash", profile: "~/.bashrc", backups, hooked: false },
    { shell: "zsh", profile: "~/.zshrc", backups, hooked: true },
  ];
}

/** Step 4: the hook of the marked shells; `sem-hook` in the url fails the first one. */
async function initHook({ shells }) {
  await sleep(600);
  const found = await initShells();
  return shells.map((name, i) => {
    const one = found.find((s) => s.shell === name);
    if (/sem-hook/.test(savedUrl) && i === 0) {
      return { outcome: "failed", shell: name, reason: "escrever o perfil: acesso negado" };
    }
    return one?.hooked ? { outcome: "already_there", shell: name, profile: one.profile } : { outcome: "installed", shell: name, profile: one?.profile ?? "" };
  });
}

async function checkNow() {
  if (scenario === "lento") {
    await sleep(5000);
  }
  if (scenario === "ocupado") {
    return { outcome: "busy" };
  }
  if (scenario === "erro") {
    throw new Error("git ls-remote git@github.com:exemplo/agsync-config.git: Permission denied (publickey).");
  }
  await sleep(1200);
  checkedAt = Date.now();
  return { outcome: "done", text: scenario === "inacessivel" ? "remoto inacessivel, nada mudou: fatal: Could not read from remote repository." : `sem novidade em ${remote.slice(0, 7)}` };
}

/**
 * Saúde: `?saude=` picks what the doctor finds. `normal` has a missing schedule (the warning
 * with its fix) and a missing secret; `limpo` finds nothing wrong; `problema` has the schedule
 * pointing to another agsync; `parou` stops before the end; `erro` fails; `lento` takes 20 s;
 * `sem-cli` has no agsync next to the app, so the schedule is not judged; `sem-agendador` makes "Reinstalar agendamento" fail; `dois-agsync` finds a Scoop agsync in PATH
 * besides the app's. Reinstalling fixes the schedule.
 */
const healthScenario = new URLSearchParams(globalThis.location?.search).get("saude") ?? "normal";

/**
 * Segredos: `?segredos=` picks the table. `normal` has one secret missing, one in secrets.env and
 * one from the environment; `vazio` has none; `sem-yaml` has no agsync.yaml applied here, so nothing
 * says who uses what; `erro` fails to read; `lento` takes 4 s; `falha-ao-gravar` fails to write.
 * Setting one changes the table, and the doctor stops offering it. The mock keeps the names only:
 * the value is never stored, as it is not in the app.
 */
const secretsScenario = new URLSearchParams(globalThis.location?.search).get("segredos") ?? "normal";
const secretRows = secretsScenario === "vazio"
  ? []
  : [
      { name: "CONTEXT7_API_KEY", source: "missing", in_file: false, used_by: secretsScenario === "sem-yaml" ? [] : ["mcp context7"] },
      { name: "GITHUB_TOKEN", source: "file", in_file: true, used_by: secretsScenario === "sem-yaml" ? [] : ["mcp github"] },
      { name: "OPENAI_API_KEY", source: "env", in_file: false, used_by: secretsScenario === "sem-yaml" ? [] : ["mcp docs", "mcp search"] },
    ];

async function secrets() {
  if (secretsScenario === "lento") {
    await sleep(4000);
  }
  await sleep(250);
  if (secretsScenario === "erro") {
    throw new Error("ler ~/.config/agsync/secrets.env: acesso negado");
  }
  return { file: "~/.config/agsync/secrets.env", rows: structuredClone(secretRows), references_read: secretsScenario !== "sem-yaml" };
}

async function secretSet({ name, value }) {
  await sleep(500);
  if (!/^[A-Za-z_][A-Za-z0-9_]*$/.test(name)) {
    throw new Error("nome invalido (use letras, numeros e _)");
  }
  if (!value) {
    throw new Error("valor vazio; nada gravado");
  }
  if (secretsScenario === "falha-ao-gravar") {
    throw new Error("gravar ~/.config/agsync/secrets.env: acesso negado");
  }
  const row = secretRows.find((r) => r.name === name);
  if (row) {
    row.in_file = true;
    row.source = row.source === "env" ? "env" : "file";
  } else {
    secretRows.push({ name, source: "file", in_file: true, used_by: [] });
    secretRows.sort((a, b) => a.name.localeCompare(b.name));
  }
}
let scheduleFixed = false;

function healthChecks() {
  const schedule = healthScenario === "sem-cli"
    ? { level: "info", text: "agendamento nao verificado aqui (a CLI agsync nao esta ao lado do app); instale a CLI e rode `agsync init` no terminal" }
    : scheduleFixed || healthScenario === "limpo"
    ? { level: "ok", text: "agendamento ok: roda `/opt/agsync/agsync check`" }
    : healthScenario === "problema"
      ? { level: "problem", text: "agendamento aponta para outro binario (/old/agsync); rode `agsync schedule install` para usar /opt/agsync/agsync", fix: "schedule" }
      : { level: "warn", text: "agendamento ausente; o `agsync hook` dispara o check quando o shell abre; rode `agsync schedule install`", fix: "schedule" };
  const checks = [
    { level: "ok", text: "git 2.45.1" },
    ...(healthScenario === "dois-agsync"
      ? [{ level: "warn", text: "2 agsync no PATH; o ativo e C:\\Program Files\\agsync\\agsync.exe; tambem: C:\\Users\\voce\\scoop\\shims\\agsync.exe. Remova o que sobra: `scoop uninstall agsync` (nada foi removido)" }]
      : []),
    { level: "info", text: "agentes: claude-code, codex detectados; gemini ausente" },
    { level: "ok", text: "secrets.env acessivel so pelo usuario" },
    { level: "ok", text: "backups em ~/.local/share/agsync/backups" },
    schedule,
    { level: "ok", text: "repo acessivel: git@github.com:exemplo/agsync-config.git (main)" },
  ];
  for (const row of secretRows.filter((r) => r.source === "missing" && r.used_by.length > 0)) {
    checks.push({ level: "problem", text: `mcp ${row.used_by[0].replace("mcp ", "")}: segredo ${row.name} ausente; defina com \`agsync secret set ${row.name}\` ou exporte ${row.name}`, fix: { secret: row.name } });
  }
  return { checks, complete: healthScenario !== "parou", error: healthScenario === "parou" ? "ler machine.toml: arquivo ilegivel" : null };
}

async function health() {
  if (healthScenario === "lento") {
    await sleep(20_000);
  }
  if (healthScenario === "erro") {
    throw new Error("o agsync ao lado do app nao respondeu");
  }
  await sleep(900);
  return { report: healthChecks(), schedule_checked: healthScenario !== "sem-cli", ran_at: new Date().toISOString().replace(/\.\d+Z$/, "Z") };
}

async function reinstallSchedule() {
  await sleep(900);
  if (healthScenario === "sem-agendador") {
    return { scheduling: { status: "failed", reason: "schtasks /Create: acesso negado" }, health: await health() };
  }
  scheduleFixed = true;
  return { scheduling: { status: "scheduled", exe: "/opt/agsync/agsync", minutes: 15, notes: [] }, health: await health() };
}

let historyReads = 0;
const previousCommit = "1c07e9b4d5e6f708192a3b4c5d6e7f8091a2b3c4";

/**
 * Histórico: `?estado=` as in the other screens. `normal` has a previous commit, backups and
 * checks; `vazio` is a machine with no machine.toml; `nunca` never applied; `sem-anterior` applied
 * one commit only; `parcial` has the last apply with failures (the previous commit is the current
 * one); `lento`, `erro`, `erro-uma-vez` and `travado` as in the panel.
 */
async function history() {
  historyReads += 1;
  if (scenario === "lento") {
    await sleep(5000);
  }
  if (scenario === "travado") {
    await new Promise(() => {});
  }
  if (scenario === "erro" || (scenario === "erro-uma-vez" && historyReads <= 1)) {
    throw new Error("/home/voce/.local/share/agsync/state.json invalido: expected value at line 1 column 1");
  }
  const backupsDir = "~/.local/share/agsync/backups";
  if ((scenario === "vazio" && !machineSaved) || scenario === "nunca") {
    return { configured: scenario === "nunca" || machineSaved, current: null, previous: null, items: 0, agents: 0, backups_dir: backupsDir, backups: [], backups_total: 0, checks: [] };
  }
  const now = Date.now();
  const at = (minutes) => iso(now - minutes * 60_000);
  const current = { sha: applied, committed_at: "2026-11-28T14:05:00Z" };
  const previous = scenario === "sem-anterior" ? null
    : scenario === "parcial" ? current
      : { sha: previousCommit, committed_at: "2026-11-21T09:40:00Z" };
  const backups = [
    { name: "claude.json.1764590460000", file: "claude.json", agent: "claude", taken_at: at(60 * 26), folder: false },
    { name: "settings.json.1764590460001", file: "settings.json", agent: "claude", taken_at: at(60 * 26), folder: false },
    { name: "codex-config.toml.1764590460002", file: "codex-config.toml", agent: "codex", taken_at: at(60 * 26), folder: false },
    { name: "skill-review-1764590460003", file: "skill review", agent: null, taken_at: at(60 * 26), folder: true },
    { name: "claude.json.1763977200000", file: "claude.json", agent: "claude", taken_at: at(60 * 24 * 8), folder: false },
    { name: "shell-bash.1763900000000", file: "perfil do bash", agent: null, taken_at: at(60 * 24 * 9), folder: false },
  ];
  const checks = [
    { at: at(12), text: `agsync: 6 mudancas pendentes (${remote.slice(0, 7)}); rode \`agsync apply\` (ja avisado)`, level: "pending" },
    { at: at(27), text: `agsync: 6 mudancas pendentes (${remote.slice(0, 7)}); rode \`agsync apply\` (notificado)`, level: "pending" },
    { at: at(42), text: "remoto inacessivel, nada mudou: ssh: connect to host github.com port 22: Network is unreachable", level: "error" },
    { at: at(57), text: `sem novidade em ${applied}`, level: "info" },
    { at: at(58), text: "agsync 0.18.0 e a ultima versao", level: "info" },
  ];
  const partialItems = scenario === "parcial" ? { items: 11, agents: 3 } : { items: 12, agents: 3 };
  return { configured: true, current, previous, ...partialItems, backups_dir: backupsDir, backups, backups_total: backups.length, checks };
}

/**
 * The plan of the rollback: from the commit applied back to the previous one, which drops what
 * the current commit added. `?estado=parcial` goes back to the same commit (B -> B) with nothing
 * to change; `rollback-sumiu` cannot read the previous commit (gone from the remote after a
 * force-push); `lento` and `travado` as in the plan.
 */
async function rollbackPlan() {
  if (scenario === "lento") {
    await sleep(5000);
  }
  if (scenario === "travado") {
    await new Promise(() => {});
  }
  if (scenario === "rollback-sumiu") {
    throw new Error(`git fetch ${previousCommit.slice(0, 7)}: fatal: remote error: upload-pack: not our ref ${previousCommit}`);
  }
  if (scenario === "parcial") {
    return { ...structuredClone(status), applied, remote: applied, agents: status.agents.map((a) => ({ ...a, changes: [] })), builds: [], warnings: [] };
  }
  return {
    ...structuredClone(status),
    applied,
    remote: previousCommit,
    builds: [],
    warnings: [],
    agents: [
      { agent: "claude", changes: [
        { kind: "mcp", name: "linear", action: "remove", detail: null, origin: null },
        { kind: "skill", name: "review", action: "update", detail: "volta ao conteúdo de 1c07e9b", origin: null },
      ] },
      { agent: "codex", changes: [{ kind: "mcp", name: "linear", action: "remove", detail: null, origin: null }] },
    ],
  };
}

/** `rollback`: `?estado=rollback-recusado` is refused (the history moved), `falha` fails one item. */
async function rollbackRun(args, onEvent) {
  const plan = await rollbackPlan();
  if (scenario === "rollback-recusado" || args.from !== plan.applied || args.to !== plan.remote) {
    return { outcome: "refused", reason: `o historico mudou desde a revisao (${args.from.slice(0, 7)} -> ${args.to.slice(0, 7)} virou 8d41e07 -> ${applied.slice(0, 7)}): nada foi aplicado; revise de novo` };
  }
  const events = [];
  let failures = 0;
  for (const agent of plan.agents) {
    for (const change of agent.changes) {
      const event = scenario === "falha" && change.name === "review"
        ? { event: "item_failed", agent: agent.agent, kind: change.kind, name: change.name, error: "copiar skill review: Acesso negado. (os error 5)" }
        : { event: "written", agent: agent.agent, kind: change.kind, name: change.name, action: change.action };
      failures += event.event === "item_failed" ? 1 : 0;
      events.push(event);
      onEvent?.(event);
      await sleep(350);
    }
  }
  const mcpWritten = events.some((e) => e.event === "written" && e.kind === "mcp");
  return {
    outcome: "applied",
    applied: {
      plan: { agents: plan.agents, builds: [], warnings: [] },
      skipped: plan.skipped,
      imported_build: false,
      pending: true,
      confirmed: true,
      events,
      failures,
      mcp_written: mcpWritten,
      hints: mcpWritten ? ["claude: reinicie o Claude Code e confira com /mcp."] : [],
    },
  };
}

/**
 * Bandeja: `?bandeja=` picks what the tray shows. `normal` has changes pending and a newer agsync;
 * `em-dia` has nothing; `versao` only the newer agsync; `problema` an agsync.yaml that does not
 * validate; `vazio` a machine with no machine.toml; `scoop` is `normal` installed by Scoop (the
 * update only shows the command); `instalador` is `normal` shipped by the app's installer (the
 * update only points to the new deb); `app` is `normal` in an app that updates itself; `erro` fails to
 * read; `lento` takes 5 s to read and to update; `falha-update` fails the update with the output of
 * agsync update; `falha-app` fails the app's update on a bad signature.
 */
const trayScenario = new URLSearchParams(globalThis.location?.search).get("bandeja") ?? "normal";
let trayUpdated = false;

const trayItem = {
  review: "Revisar pendências…",
  setup: "Configurar esta máquina…",
  health: "Abrir saúde…",
  panel: "Abrir painel",
  update: "Atualizar agsync para 0.20.0…",
  quit: "Sair",
};

/** @returns {import("./ipc.js").TrayView} */
function trayView() {
  const newer = trayUpdated || ["em-dia", "problema", "vazio"].includes(trayScenario) ? null : "0.20.0";
  const pick = {
    "em-dia": { icon: "up_to_date", title: "Em dia", ids: ["panel"] },
    versao: { icon: "update", title: "agsync 0.20.0 disponível (atual 0.19.1)", ids: ["panel"] },
    problema: { icon: "problem", title: "agsync.yaml inválido no commit 8d41e07", ids: ["health", "panel"] },
    vazio: { icon: "pending", title: "Máquina não configurada", ids: ["setup", "panel"] },
  }[trayScenario] ?? { icon: "pending", title: "6 mudanças pendentes (8d41e07)", ids: ["review", "panel"] };
  const icon = pick.icon === "update" && !newer ? "up_to_date" : pick.icon;
  const ids = [...pick.ids, ...(newer ? ["update"] : []), "quit"];
  return {
    configured: trayScenario !== "vazio",
    icon,
    title: icon === "up_to_date" ? "Em dia" : pick.title,
    repo: trayScenario === "vazio" ? null : `${status.repo} · ${status.git_ref}`,
    items: ids.map((id) => ({ id, label: trayItem[id] })),
    current: trayUpdated ? "0.20.0" : "0.19.1",
    newer,
    scoop: trayScenario === "scoop",
    installer: ["instalador", "app", "falha-app"].includes(trayScenario),
    app_update: ["app", "falha-app"].includes(trayScenario),
  };
}

async function tray() {
  if (trayScenario === "lento") {
    await sleep(5000);
  }
  if (trayScenario === "erro") {
    throw new Error("C:\\Users\\voce\\AppData\\Roaming\\agsync\\machine.toml invalido: TOML parse error at line 1, column 8");
  }
  return trayView();
}

async function updateCli() {
  await sleep(trayScenario === "lento" ? 5000 : 1200);
  if (trayScenario === "scoop") {
    throw new Error("o agsync foi instalado pelo Scoop: rode scoop update agsync no terminal");
  }
  if (trayScenario === "instalador") {
    throw new Error("a CLI agsync veio com o app: atualize pelo app (no deb, pelo pacote novo da página de releases)");
  }
  if (trayScenario === "falha-update") {
    throw new Error("agsync update saiu com código 1: release v0.20.0 ainda sem binarios em https://github.com/Chamoouske/agsync/releases/download/v0.20.0; tente mais tarde. Nada foi trocado");
  }
  trayUpdated = true;
  return "agsync atualizado para 0.20.0";
}

/** "Iniciar com o sistema": off until turned on, as in a new install. */
let autostartOn = false;

async function autostartSet({ enabled }) {
  await sleep(300);
  autostartOn = Boolean(enabled);
  return autostartOn;
}

/**
 * The app's update: the download in four steps, then the install. The real app quits and reopens
 * on the new version; here the tray only stops offering it.
 * @param {Record<string, any>} _args
 * @param {(step: import("./ipc.js").UpdateStep) => void} [onEvent]
 */
async function updateApp(_args, onEvent) {
  const total = 8_400_000;
  for (let part = 1; part <= 4; part += 1) {
    await sleep(trayScenario === "lento" ? 1250 : 300);
    if (trayScenario === "falha-app" && part === 4) {
      throw new Error("a atualização do app falhou: a assinatura do pacote não confere com a chave do app. Nada foi trocado");
    }
    onEvent?.({ kind: "downloading", downloaded: (total / 4) * part, total });
  }
  onEvent?.({ kind: "installing" });
  trayUpdated = true;
  return "0.20.0";
}

const commands = {
  status: read,
  rollback_plan: rollbackPlan,
  rollback: rollbackRun,
  panel,
  init_test: initTest,
  init_save: initSave,
  init_schedule: initSchedule,
  init_shells: initShells,
  init_hook: initHook,
  health,
  secrets,
  secret_set: secretSet,
  reinstall_schedule: reinstallSchedule,
  check_now: checkNow,
  apply,
  history,
  tray,
  update_cli: updateCli,
  update_app: updateApp,
  autostart: async () => autostartOn,
  autostart_set: autostartSet,
  show_backup: async ({ name }) => {
    console.info(`mock: mostraria o backup ${name} na pasta`);
    return `~/.local/share/agsync/backups/${name}`;
  },
  open_backups: async () => {
    console.info("mock: abriria a pasta de backups");
    return "~/.local/share/agsync/backups";
  },
  quit_confirmed: async () => {
    console.info("mock: o app fecharia quando a aplicação terminasse");
  },
  open_logs: async () => {
    console.info("mock: abriria o log do app");
    return "~/.local/share/agsync/logs/app.log";
  },
};

/**
 * Sample answer of a Tauri command.
 * @param {string} command
 * @param {Record<string, any>} [args]
 * @param {(event: import("./ipc.js").ApplyEvent) => void} [onEvent]
 * @returns {Promise<any>}
 */
export async function mock(command, args, onEvent) {
  if (!(command in commands)) {
    throw new Error(`mock sem o comando ${command}`);
  }
  return commands[command](args ?? {}, onEvent);
}
