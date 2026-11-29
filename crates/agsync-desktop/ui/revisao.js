/**
 * "Revisão e aplicação": `agsync diff` + `agsync apply`, the only door to apply. Panel and
 * tray open this screen; none of them applies by itself. The screen draws a plan it is
 * given, so rollback can show the plan of the previous commit with the same blocks.
 */
import { banner, button, el, pill } from "./dom.js";
import { invoke } from "./ipc.js";
import { agentsWithChanges, canAdopt, changes, closing, conflicts, countChanges, describe, isEmpty, op, shortSha, splitSkipped, summarize } from "./plan.js";

/**
 * idle → loading → ready | empty | error; ready → applying → result | error.
 * The state outlives the screen: an apply goes on, and shows its result, when the user
 * looks at another screen meanwhile.
 */
const view = {
  state: "idle",
  /** `--adopt`: every manual install of the same name is adopted at once. */
  adopt: false,
  /** @type {import("./ipc.js").StatusView | null} */
  plan: null,
  /** @type {import("./ipc.js").Applied | null} */
  result: null,
  error: "",
  errorTitle: "",
  /** What to focus after the next draw. */
  refocus: "",
  /** The apply ended while another screen was open. */
  unseen: false,
};

const root = el("div", { className: "stack review" });
/** Rows of the apply in course, appended as the steps arrive. */
let progress = null;
/** Answers of a read that was replaced by a newer one are ignored. */
let reads = 0;

/**
 * The screen's content. `entering` is true when the user just arrived, so the plan is
 * read again; an apply in course is never interrupted.
 * @param {boolean} entering
 */
export function mountReview(entering) {
  if (view.state === "applying") {
    return root;
  }
  if (view.state === "result" && view.unseen) {
    view.unseen = false;
    return root;
  }
  if (entering || view.state === "idle") {
    refresh();
  }
  return root;
}

function message(error) {
  return error instanceof Error ? error.message : String(error);
}

async function refresh() {
  const mine = ++reads;
  view.state = "loading";
  draw();
  try {
    const plan = await invoke("status", { adopt: view.adopt });
    if (mine !== reads) {
      return;
    }
    view.plan = plan;
    view.state = isEmpty(plan) ? "empty" : "ready";
  } catch (error) {
    if (mine !== reads) {
      return;
    }
    view.error = message(error);
    view.errorTitle = "Não consegui ler o plano";
    view.state = "error";
  }
  draw();
}

function draw() {
  progress = null;
  // A focus request waits for the draw of the state it is for, not for "carregando".
  const focus = view.state === "loading" ? "" : view.refocus;
  if (view.state !== "loading") {
    view.refocus = "";
  }
  root.replaceChildren(...content());
  const target = { adopt: "#adopt-box", result: "#result-title", error: "#error-title", apply: "#apply-title" }[focus];
  const node = target ? root.querySelector(target) : null;
  if (node) {
    node.focus();
  }
}

function content() {
  switch (view.state) {
    case "loading":
      return loadingView();
    case "error":
      return [errorView()];
    case "empty":
      return emptyView(view.plan);
    case "ready":
      return readyView(view.plan);
    case "applying":
      return applyingView();
    case "result":
      return resultView(view.result);
    default:
      return [];
  }
}

function spinner() {
  return el("div", { className: "spin", attrs: { role: "status", "aria-label": "Carregando" } });
}

function loadingView() {
  const box = el("div", { className: "banner info" },
    spinner(),
    el("div", { className: "grow" }, el("div", { className: "t" }, "Lendo o plano: agsync diff")));
  const skeleton = el("div", { className: "panel" },
    el("div", { className: "body stack" }, ...["72%", "54%", "86%"].map((w) => el("div", { className: "sk", style: `width:${w}` }))));
  return [box, skeleton];
}

function errorView() {
  const retry = button("Tentar de novo", "btn", false, refresh);
  const box = banner("bad", view.errorTitle, view.error, retry);
  box.setAttribute("role", "alert");
  const title = box.querySelector(".t");
  title.id = "error-title";
  title.tabIndex = -1;
  return el("div", { className: "stack" }, box,
    el("p", { className: "muted" }, "Próximo passo: confira a rede e o acesso ao repo e tente de novo. Se continuar, rode ", el("code", {}, "agsync diff"), " no terminal para ver a saída completa."));
}

function emptyView(plan) {
  return [
    el("div", { className: "empty" },
      el("h2", { textContent: "Nada a mudar" }),
      el("p", { textContent: `Esta máquina já está como o repo manda (commit ${shortSha(plan.remote)}).` }),
      el("a", { className: "btn", href: "#painel", textContent: "Voltar ao painel" })),
    ...notes(plan),
    ...skippedPanel(plan.skipped),
  ];
}

function readyView(plan) {
  return [
    planHeader(plan),
    ...notes(plan),
    ...agentsWithChanges(plan).map(agentPanel),
    ...skippedPanel(plan.skipped),
  ];
}

/** Warnings, third-party builds and manual installs: what to read before applying. */
function notes(plan) {
  return [
    ...plan.warnings.map((w) => banner("warn", w)),
    ...buildsBanner(plan),
    ...conflictsBanner(plan),
  ];
}

function commit(sha) {
  return el("code", { className: "mono", title: sha ?? "" }, sha ? shortSha(sha) : "nada aplicado");
}

function planHeader(plan) {
  const n = countChanges(plan);
  const legend = el("span", { className: "legend" },
    ...["add:+:adiciona", "alt:~:altera", "del:−:remove"].map((item) => {
      const [kind, sign, word] = item.split(":");
      return el("span", {}, el("b", { className: `op ${kind}`, attrs: { "aria-hidden": "true" } }, sign), ` ${word}`);
    }));
  const apply = button(n > 0 ? `Aplicar ${changes(n)}` : "Aplicar", "btn pri", false, () => openDialog());
  return el("div", { className: "panel" },
    el("div", { className: "body plan" },
      el("div", { className: "grow stack" },
        el("div", { className: "row" }, el("span", { className: "muted" }, "Plano"), commit(plan.applied), "→", commit(plan.remote),
          el("b", {}, `· ${changes(n)}`)),
        legend),
      apply));
}

function buildsBanner(plan) {
  if (plan.builds.length === 0) {
    return [];
  }
  const blocks = plan.builds.map((b) => el("div", { className: "build" },
    el("div", { className: "row" }, el("b", { className: "mono", textContent: b.name }),
      el("span", { className: "mono muted", textContent: `${b.repo}@${shortSha(b.sha)} (${b.git_ref})` })),
    b.origin ? el("p", { className: "muted" }, `Vem de ${b.origin}: a confirmação é sempre pedida, mesmo com silentUpdate.`) : "",
    el("p", { className: "muted" }, "Comando exato, rodado na pasta do repo:"),
    el("pre", { className: "mono cmd", textContent: b.commands.join("\n") })));
  return [el("div", { className: "banner bad", attrs: { role: "group", "aria-labelledby": "build-title" } },
    el("div", { className: "grow stack" },
      el("div", { className: "t", id: "build-title", textContent: "Este apply executa código de terceiros nesta máquina" }),
      ...blocks))];
}

function conflictsBanner(plan) {
  if (!canAdopt(plan)) {
    return [];
  }
  const manual = conflicts(plan);
  const adopted = plan.agents.flatMap((a) => a.changes.filter((c) => c.action === "adopt").map((change) => ({ agent: a.agent, change })));
  const list = (manual.length > 0 ? manual : adopted).map(({ agent, change }) => `${agent} · ${change.kind} ${change.name}`);
  const title = view.adopt
    ? `${adopted.length === 1 ? "1 instalação manual será adotada" : `${adopted.length} instalações manuais serão adotadas`}`
    : `${manual.length === 1 ? "1 instalação manual de mesmo nome fica" : `${manual.length} instalações manuais de mesmo nome ficam`} como está${manual.length === 1 ? "" : "m"}`;
  const box = el("input", { type: "checkbox", id: "adopt-box", checked: view.adopt });
  box.addEventListener("change", () => {
    view.adopt = box.checked;
    view.refocus = "adopt";
    refresh();
  });
  return [el("div", { className: "banner warn" },
    el("div", { className: "grow stack" },
      el("div", { className: "t", textContent: title }),
      el("p", { className: "mono", textContent: list.join(" · ") }),
      el("label", { className: "check" }, box,
        el("span", {}, "Adotar todas de uma vez ", el("span", { className: "muted" },
          "(agsync apply --adopt): o agsync passa a gerenciar essas instalações e as versões manuais são substituídas, com backup antes. Não dá para escolher uma a uma.")))))];
}

function agentPanel(agent) {
  const n = agent.changes.filter((c) => c.action !== "conflict").length;
  return el("section", { className: "panel", attrs: { "aria-label": `Mudanças de ${agent.agent}` } },
    el("header", {}, el("h2", { textContent: agent.agent }), pill("info", changes(n))),
    el("ul", { className: "chgs" }, ...agent.changes.map(changeRow)));
}

/** @param {import("./ipc.js").ChangeView} change */
function changeRow(change) {
  const o = op(change.action);
  return el("li", { className: "chg" },
    el("span", { className: `op ${o.kind}`, attrs: { role: "img", "aria-label": o.label }, textContent: o.sign }),
    el("span", { className: "kind", textContent: change.kind }),
    el("div", { className: "what" },
      el("span", { className: "mono nm", textContent: change.name }),
      el("span", { className: "muted", textContent: o.label }),
      change.detail ? el("span", { className: "mono muted det", textContent: change.detail }) : "",
      change.origin ? el("span", { className: "muted", textContent: `de ${change.origin}` }) : ""));
}

function skippedPanel(skipped) {
  if (skipped.length === 0) {
    return [];
  }
  return [el("section", { className: "panel", attrs: { "aria-label": "Pulados" } },
    el("header", {}, el("h2", { textContent: "Pulados" }), pill("info", String(skipped.length))),
    el("ul", { className: "chgs" }, ...skipped.map((line) => {
      const { who, reason } = splitSkipped(line);
      return el("li", { className: "chg skip" },
        el("span", { className: "op keep", attrs: { "aria-hidden": "true" } }, "="),
        el("div", { className: "what" }, who ? el("b", { className: "mono nm", textContent: who }) : "", el("span", { className: "muted", textContent: reason })));
    })))];
}

/** Confirmation of Aplicar: backup, restart, and the third-party checkbox when there is a build. */
function openDialog() {
  const plan = view.plan;
  const n = countChanges(plan);
  const risky = plan.builds.length > 0;
  const adopted = plan.agents.flatMap((a) => a.changes).filter((c) => c.action === "adopt").length;
  const consent = risky
    ? el("input", { type: "checkbox", id: "third-party-box" })
    : null;
  const go = button(n > 0 ? `Aplicar ${changes(n)}` : "Aplicar", "btn pri", risky, () => {
    dialog.close("apply");
    start(Boolean(consent?.checked));
  });
  const cancel = button("Cancelar", "btn", false, () => dialog.close("cancel"));
  consent?.addEventListener("change", () => {
    go.disabled = !consent.checked;
  });
  const dialog = el("dialog", { className: "dlg", attrs: { "aria-labelledby": "dlg-title", "aria-describedby": "dlg-text" } },
    el("h2", { id: "dlg-title", textContent: n > 0 ? `Aplicar ${changes(n)}?` : "Aplicar?" }),
    el("div", { id: "dlg-text", className: "stack" },
      el("p", {}, `Vai aplicar o commit `, commit(plan.remote), ` nesta máquina.`),
      el("p", {}, "Antes de escrever, o agsync faz backup da configuração de cada agente que vai mudar."),
      el("p", {}, "Depois, reinicie o agente para as mudanças de MCP valerem: o app não reinicia nada sozinho."),
      adopted > 0 ? el("p", {}, `${adopted === 1 ? "1 instalação manual será substituída" : `${adopted} instalações manuais serão substituídas`} pela do agsync.yaml (adotar).`) : "",
      risky ? el("div", { className: "banner bad" },
        el("div", { className: "grow stack" },
          el("div", { className: "t", textContent: `${plan.builds.length === 1 ? "1 build executa" : `${plan.builds.length} builds executam`} código de terceiros` }),
          el("p", { className: "mono", textContent: plan.builds.map((b) => `${b.name}: ${b.commands.join(" && ")}`).join("\n") }),
          el("label", { className: "check" }, consent, el("span", {}, "Entendo que isto executa código de terceiros nesta máquina, em todos os builds deste apply.")))) : "",
      el("p", { className: "muted" }, "Cancelar não muda nada.")),
    el("div", { className: "actions" }, cancel, go));
  dialog.addEventListener("close", () => dialog.remove());
  document.body.append(dialog);
  dialog.showModal();
  cancel.focus();
}

async function start(thirdParty) {
  view.state = "applying";
  view.refocus = "apply";
  draw();
  try {
    view.result = await invoke("apply", { adopt: view.adopt, reviewed: view.plan.remote, thirdParty }, (event) => addRow(describe(event)));
    view.state = "result";
    view.refocus = "result";
  } catch (error) {
    view.error = message(error);
    view.errorTitle = "O apply não terminou";
    view.state = "error";
    view.refocus = "error";
  }
  view.unseen = !root.isConnected;
  draw();
}

function applyingView() {
  progress = el("ul", { className: "chgs", attrs: { role: "log", "aria-live": "polite", "aria-label": "Andamento do apply" } });
  const box = el("div", { className: "banner info" },
    spinner(),
    el("div", { className: "grow stack" },
      el("div", { className: "t", id: "apply-title", tabIndex: -1, textContent: "Aplicando: agsync apply" }),
      el("p", { className: "muted", textContent: "Não dá para cancelar no meio: parar agora deixaria a configuração pela metade. Cada item aparece abaixo quando termina." })));
  return [box, el("section", { className: "panel", attrs: { "aria-label": "Itens aplicados" } }, progress)];
}

function addRow(row) {
  progress?.append(resultRow(row));
}

function resultRow(row) {
  const kind = { ok: "ok", fail: "bad", info: "info" }[row.state];
  return el("li", { className: "res" },
    pill(kind, row.tag ?? { ok: "aplicado", fail: "falhou", info: "info" }[row.state]),
    el("div", { className: "what" },
      el("span", { className: "mono nm", textContent: row.title }),
      row.note ? el("span", { className: "muted", textContent: row.note }) : "",
      row.output ? el("pre", { className: "mono out", textContent: row.output }) : ""));
}

/** @param {import("./ipc.js").Applied} applied */
function resultView(applied) {
  const sum = summarize(applied);
  const failed = applied.failures > 0;
  const line = closing(sum);
  const head = banner(failed ? "bad" : "ok",
    failed ? `${applied.failures === 1 ? "1 item falhou" : `${applied.failures} itens falharam`}; os demais foram aplicados` : "Aplicado",
    line);
  head.setAttribute("role", failed ? "alert" : "status");
  const title = head.querySelector(".t");
  title.id = "result-title";
  title.tabIndex = -1;
  const rows = applied.events.filter((e) => e.event !== "build_started").map((e) => resultRow(describe(e)));
  const logNote = el("p", { className: "muted", attrs: { role: "status" } });
  const actions = el("div", { className: "row" },
    failed ? button("Abrir log", "btn", false, async () => {
      try {
        await invoke("open_logs");
        logNote.textContent = "Pasta de logs aberta no gerenciador de arquivos.";
      } catch (error) {
        logNote.textContent = `Não consegui abrir a pasta de logs: ${message(error)}`;
      }
    }) : "",
    failed ? button("Tentar de novo", "btn pri", false, refresh) : "",
    el("a", { className: "btn", href: "#painel", textContent: "Voltar ao painel" }));
  const restart = applied.mcp_written || applied.hints.length > 0
    ? [banner("info", "Reinicie o agente para as mudanças de MCP valerem", applied.hints.join("\n"))]
    : [];
  return [
    head,
    ...restart,
    rows.length > 0 ? el("section", { className: "panel", attrs: { "aria-label": "Resultado por item" } },
      el("header", {}, el("h2", { textContent: "Resultado por item" })),
      el("ul", { className: "chgs" }, ...rows)) : "",
    ...skippedPanel(applied.skipped),
    failed ? el("p", { className: "muted" }, "Tentar de novo lê o plano outra vez: só o que falhou continua nele, e você confirma de novo.") : "",
    actions,
    logNote,
  ];
}
