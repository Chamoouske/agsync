/**
 * Sample answers of the Tauri commands, for the frontend in a plain browser.
 *
 * `?estado=` picks what the screens show, like the prototype's Normal/Vazio/Carregando/Erro
 * buttons: `normal` (the default), `vazio` (nothing to change), `lento` (each answer takes
 * five seconds), `erro` (every read fails), `erro-uma-vez` (the first read fails) and
 * `falha` (the first apply fails on one item, and the plan then shows it pending at the commit
 * already applied, as after a real partial apply; the next apply works) and `build-mudou`
 * (the apply refuses: a build moved since the review), `travado` (a read never answers: with
 * `&timeout=2000` the screen gives up after 2 s) and `excecao` (the apply answers something the
 * screen cannot draw: an exception outside the screens' own error handling).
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

const commands = {
  status: read,
  apply,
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
