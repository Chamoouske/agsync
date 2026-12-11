/**
 * "Revisão e aplicação": `agsync diff` + `agsync apply`, the only door to apply. Panel and
 * tray open this screen; none of them applies by itself. The screen draws a plan it is
 * given, so rollback shows the plan of the previous commit with the same blocks: the
 * Histórico screen calls `openRollback`, the review reads `rollback_plan` instead of `status`
 * and applies with `rollback`.
 */
import { banner, button, el, pill } from "./dom.js";
import { logButton, reportFailure } from "./erro.js";
import { invoke, TimeoutError } from "./ipc.js";
import { agentsWithChanges, canAdopt, changes, closing, conflicts, countChanges, describe, isEmpty, isPending, nothingApplied, op, plural, reviewed, shortSha, splitRows, splitSkipped, summarize } from "./plan.js";

/**
 * idle → loading → ready | empty | error; ready → applying → result | error.
 * The state outlives the screen: an apply goes on, and shows its result, when the user
 * looks at another screen meanwhile.
 */
const view = {
  state: "idle",
  /** `apply`, or `rollback`: the plan is the previous commit's and Aplicar runs `agsync rollback`. */
  mode: "apply",
  /** How the last rollback stopped, for what the error says: plan, refused or broke. */
  stop: "",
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
  /** The read has taken longer than usual and is still running. */
  slow: false,
  /** The read was given up on, but may still be running. */
  timedOut: false,
};

const root = el("div", { className: "stack review" });
/** Rows of the apply in course, appended as the steps arrive. */
let progress = null;
/** Answers of a read that was replaced by a newer one are ignored. */
let reads = 0;
/** The next visit is a rollback: set by the Histórico screen, used once. */
let rollbackNext = false;

/** "Voltar para o anterior": the next visit to the review shows the plan of the rollback. */
export function openRollback() {
  rollbackNext = true;
  location.hash = "#revisao";
}

const rolling = () => view.mode === "rollback";

/**
 * The screen's content. `entering` is true when the user just arrived, so the plan is
 * read again; an apply in course is never interrupted.
 * @param {boolean} entering
 */
export function mountReview(entering) {
  const wantsRollback = rollbackNext;
  rollbackNext = false;
  if (view.state === "applying") {
    return root;
  }
  if (view.state === "result" && view.unseen) {
    view.unseen = false;
    return root;
  }
  if (entering || view.state === "idle") {
    view.mode = wantsRollback ? "rollback" : "apply";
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
  view.slow = false;
  draw();
  const onSlow = () => {
    if (mine === reads && view.state === "loading") {
      view.slow = true;
      draw();
    }
  };
  try {
    const plan = rolling()
      ? await invoke("rollback_plan", undefined, undefined, { onSlow })
      : await invoke("status", { adopt: view.adopt }, undefined, { onSlow });
    if (mine !== reads) {
      return;
    }
    view.plan = plan;
    view.timedOut = false;
    view.state = isEmpty(plan) && !rolling() ? "empty" : "ready";
    if (!rolling()) {
      shareStatus({ state: "ok", view: plan });
    }
  } catch (error) {
    if (mine !== reads) {
      return;
    }
    view.timedOut = error instanceof TimeoutError;
    // A read given up on may still be running: say so, and do not start a second one.
    const title = rolling() ? "Não consegui ler o plano do commit anterior. Nada mudou." : "Não consegui ler o plano";
    view.stop = "plan";
    view.errorTitle = view.timedOut ? message(error) : title;
    view.error = view.timedOut ? "Ela pode ainda estar rodando em segundo plano." : message(error);
    view.state = "error";
    if (!rolling()) {
      shareStatus({ state: "error", error: message(error) });
    }
  }
  draw();
}

/** Tries again, and keeps the keyboard where the user was: on the new plan, or the new error. */
function retry() {
  view.refocus = "plan";
  refresh();
}

/** The shell shows the same status in the title bar: tell it what this read found. */
function shareStatus(status) {
  window.dispatchEvent(new CustomEvent("agsync:status", { detail: status }));
}

/** What a focus request points to, once the state it was for is drawn. */
function focusTarget(request) {
  switch (request) {
    case "adopt":
      return "#adopt-box";
    case "apply":
      return "#apply-title";
    case "result":
      return view.result?.failures > 0 ? "#retry-btn" : "#result-title";
    case "error":
      return "#retry-btn";
    case "plan":
      return { ready: "#plan-head", empty: "#empty-title", error: "#retry-btn" }[view.state] ?? "";
    default:
      return "";
  }
}

/**
 * Draws the state. If drawing itself throws (an answer the screen cannot show), the failure is
 * logged and shown, and the screen says in plain text what it could not do: never a spinner left
 * behind for something that already ended.
 */
function draw() {
  try {
    paint();
  } catch (error) {
    paintFallback(error);
  }
}

/** What to do when the result of an apply could not be shown: it may have ended all the same. */
export const APPLY_NEXT = "O apply pode ter terminado. Abra o log ou rode agsync status para conferir antes de aplicar de novo.";

function paintFallback(error) {
  progress = null;
  const applying = view.state === "applying" || view.state === "result";
  const note = el("p", { className: "muted", attrs: { role: "status" } });
  let totals = "";
  try {
    totals = view.result ? closing(summarize(view.result)) : "";
  } catch {
    // The result is what could not be read; there are no totals to give.
  }
  root.replaceChildren(el("div", { className: "stack" },
    el("h2", { textContent: applying ? "O resultado do apply não pôde ser mostrado" : "Esta tela não pôde ser mostrada" }),
    el("p", {}, applying ? APPLY_NEXT : "Recarregue o app. Se continuar, abra o log."),
    totals ? el("p", { className: "mono", textContent: totals }) : "",
    el("div", { className: "row" }, logButton(note), el("a", { className: "btn", href: "#painel", textContent: "Voltar ao painel" })),
    note));
  reportFailure("tela", error, applying ? APPLY_NEXT : undefined);
}

function paint() {
  progress = null;
  // A focus request waits for the draw of the state it is for, not for "carregando".
  const focus = view.state === "loading" ? "" : view.refocus;
  if (view.state !== "loading") {
    view.refocus = "";
  }
  root.replaceChildren(...content());
  const target = focusTarget(focus);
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
    el("div", { className: "grow stack" },
      el("div", { className: "t" }, rolling() ? "Lendo o plano do commit anterior: agsync rollback" : "Lendo o plano: agsync diff"),
      view.slow ? el("p", { className: "muted", textContent: "Ainda lendo… a leitura segue rodando em segundo plano; a primeira vez, com repositórios grandes, demora mais." }) : ""));
  const skeleton = el("div", { className: "panel" },
    el("div", { className: "body stack" }, ...["72%", "54%", "86%"].map((w) => el("div", { className: "sk", style: `width:${w}` }))));
  return [box, skeleton];
}

function errorView() {
  const again = button("Tentar de novo", "btn", false, retry);
  again.id = "retry-btn";
  const logNote = el("p", { className: "muted", attrs: { role: "status" } });
  const box = banner("bad", view.errorTitle, view.error, el("div", { className: "actions" }, logButton(logNote), again));
  box.setAttribute("role", "alert");
  if (rolling() && !view.timedOut) {
    return el("div", { className: "stack" }, box, logNote, ...rollbackNextStep(view.stop));
  }
  if (view.stop === "refused" && !view.timedOut) {
    return el("div", { className: "stack" }, box, logNote,
      el("p", { className: "muted" }, "Nada foi escrito: os agentes estão como antes. Tentar de novo lê o plano outra vez para você revisar e confirmar. Se a recusa se repetir, abra o log ou rode ", el("code", {}, "agsync diff"), " no terminal."));
  }
  return el("div", { className: "stack" }, box, logNote,
    view.timedOut
      ? el("p", { className: "muted" }, "Próximo passo: espere um pouco e tente de novo (o resultado da leitura em curso aparece, sem ler outra vez), abra o log ou rode ", el("code", {}, rolling() ? "agsync rollback" : "agsync diff"), " no terminal.")
      : el("p", { className: "muted" }, "Próximo passo: confira a rede e o acesso ao repo e tente de novo. Se continuar, rode ", el("code", {}, "agsync diff"), " no terminal para ver a saída completa."));
}

/** What each way a rollback stops means for the agents. */
const STOPS = {
  plan: "Nada foi escrito: os agentes estão como antes. Se o commit anterior sumiu do remoto (um force-push, por exemplo), o rollback não consegue mais voltar para ele.",
  refused: "Nada foi escrito: os agentes estão como antes. Tentar de novo lê o plano do rollback outra vez, para você revisar o que vale agora.",
  broke: "O rollback pode ter escrito parte da configuração. Abra o log ou rode agsync status no terminal para conferir antes de tentar de novo.",
  partial: "O commit registrado como aplicado continua o de antes do rollback, e o anterior segue o mesmo: tentar de novo lê o plano e refaz o mesmo rollback, só com o que falhou.",
};

/**
 * What to do after a rollback that stopped. The rollback never copies backups back, so they are
 * where to restore a file from by hand.
 * @param {"plan" | "refused" | "broke" | "partial"} stop
 */
function rollbackNextStep(stop) {
  return [
    el("p", { className: "muted" }, STOPS[stop] ?? STOPS.broke),
    el("p", { className: "muted" }, "Para restaurar um arquivo à mão, use os backups que o agsync fez antes de cada mudança: copie o arquivo por cima do original com o agente fechado."),
    el("div", { className: "row" }, el("a", { className: "btn", href: "#historico", textContent: "Ver os backups" })),
  ];
}

function emptyView(plan) {
  return [
    el("div", { className: "empty" },
      el("h2", { id: "empty-title", tabIndex: -1, textContent: "Nada a mudar" }),
      el("p", { textContent: `Esta máquina já está como o repo manda (commit ${shortSha(plan.remote)}).` }),
      el("a", { className: "btn", href: "#painel", textContent: "Voltar ao painel" })),
    ...notes(plan),
    ...skippedPanel(plan.skipped),
  ];
}

function readyView(plan) {
  return [
    ...rollbackBanner(plan),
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
  const apply = button(applyLabel(plan, n), "btn pri", false, () => openDialog());
  const pending = !rolling() && isPending(plan);
  const line = pending
    ? [el("span", { className: "muted" }, "Pendente em"), commit(plan.remote), el("b", {}, `· ${changes(n)}`)]
    : [el("span", { className: "muted" }, rolling() ? "Rollback" : "Plano"), commit(plan.applied), "→", commit(plan.remote), el("b", {}, `· ${changes(n)}`)];
  return el("div", { className: "panel" },
    el("div", { id: "plan-head", className: "body plan", tabIndex: -1, attrs: { role: "group", "aria-label": pending ? "Plano: itens pendentes no commit já aplicado" : "Plano de aplicação" } },
      el("div", { className: "grow stack" },
        el("div", { className: "row" }, ...line),
        pending ? el("p", { className: "muted" }, "O commit já foi aplicado, mas ainda há itens pendentes: uma aplicação anterior terminou com falhas, ou algo foi mudado à mão.") : "",
        legend),
      apply));
}

/** "Aplicar 3 mudanças", or "Voltar para 1c07e9b" in a rollback. */
function applyLabel(plan, n) {
  if (rolling()) {
    return `Voltar para ${shortSha(plan.remote)}`;
  }
  return n > 0 ? `Aplicar ${changes(n)}` : "Aplicar";
}

/** Over the plan of a rollback: which commit it goes back to, and what the check says after. */
function rollbackBanner(plan) {
  if (!rolling()) {
    return [];
  }
  const same = plan.applied === plan.remote;
  const box = banner("info", `Rollback para ${shortSha(plan.remote)}`);
  box.querySelector(".grow").append(
    el("p", {}, same
      ? "O commit anterior é o próprio commit aplicado: o último apply terminou com falhas, e o rollback aplica este commit de novo para desfazer o que aquele apply mudou."
      : `O plano abaixo aplica o commit anterior no lugar de ${shortSha(plan.applied)}, como agsync rollback no terminal.`),
    el("p", {}, "Depois, o check volta a acusar o commit remoto como pendente, até você aplicar de novo pela revisão."),
    el("p", { className: "muted" }, "O rollback não copia backups de volta: aplica o commit anterior como qualquer apply, com backup antes."));
  return [box];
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
  if (!canAdopt(plan) || rolling()) {
    return [];
  }
  const manual = conflicts(plan);
  const adopted = plan.agents.flatMap((a) => a.changes.filter((c) => c.action === "adopt").map((change) => ({ agent: a.agent, change })));
  const list = (manual.length > 0 ? manual : adopted).map(({ agent, change }) => `${agent} · ${change.kind} ${change.name}`);
  const title = view.adopt
    ? (adopted.length === 1 ? "1 instalação manual será adotada" : `${adopted.length} instalações manuais serão adotadas`)
    : (manual.length === 1 ? "1 instalação manual de mesmo nome fica como está" : `${manual.length} instalações manuais de mesmo nome ficam como estão`);
  const box = el("input", { type: "checkbox", id: "adopt-box", checked: view.adopt, attrs: { "aria-describedby": "adopt-hint" } });
  box.addEventListener("change", () => {
    view.adopt = box.checked;
    view.refocus = "adopt";
    refresh();
  });
  return [el("div", { className: "banner warn" },
    el("div", { className: "grow stack" },
      el("div", { className: "t", textContent: title }),
      el("p", { className: "mono", textContent: list.join(" · ") }),
      el("label", { className: "check" }, box, el("span", {}, "Adotar todas de uma vez ", el("code", {}, "(agsync apply --adopt)"))),
      el("p", { id: "adopt-hint", className: "muted" },
        "O agsync passa a gerenciar essas instalações e as versões manuais são substituídas, com backup antes. Não dá para escolher uma a uma.")))];
}

function agentPanel(agent) {
  const n = agent.changes.filter((c) => c.action !== "conflict").length;
  return el("section", { className: "panel", attrs: { "aria-label": `Mudanças de ${agent.agent}` } },
    el("header", {}, el("h2", { textContent: agent.agent }), n > 0 ? pill("info", changes(n)) : ""),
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
  const go = button(applyLabel(plan, n), "btn pri", risky, () => {
    dialog.close("apply");
    start(Boolean(consent?.checked));
  });
  const why = el("p", { id: "consent-hint", className: "muted", textContent: "Marque a caixa acima para liberar o Aplicar." });
  if (risky) {
    go.setAttribute("aria-describedby", "consent-hint");
  }
  const cancel = button("Cancelar", "btn", false, () => dialog.close("cancel"));
  consent?.addEventListener("change", () => {
    go.disabled = !consent.checked;
    why.hidden = consent.checked;
    if (consent.checked) {
      go.removeAttribute("aria-describedby");
    } else {
      go.setAttribute("aria-describedby", "consent-hint");
    }
  });
  const dialog = el("dialog", { className: "dlg", attrs: { "aria-labelledby": "dlg-title", "aria-describedby": "dlg-text" } },
    el("h2", { id: "dlg-title", textContent: `${applyLabel(plan, n)}?` }),
    el("div", { id: "dlg-text", className: "stack" },
      rolling()
        ? el("p", {}, `Vai voltar do commit `, commit(plan.applied), ` para o anterior, `, commit(plan.remote), `, nesta máquina. Depois, o check volta a acusar o commit remoto como pendente.`)
        : el("p", {}, `Vai aplicar o commit `, commit(plan.remote), ` nesta máquina.`),
      rolling() && n === 0 ? el("p", {}, "Nenhum item muda: só o commit registrado como aplicado volta para o anterior.") : "",
      el("p", {}, "Antes de escrever, o agsync faz backup da configuração de cada agente que vai mudar."),
      el("p", {}, "Depois, reinicie o agente para as mudanças de MCP valerem: o app não reinicia nada sozinho."),
      adopted > 0 ? el("p", {}, `${adopted === 1 ? "1 instalação manual será substituída" : `${adopted} instalações manuais serão substituídas`} pela do agsync.yaml (adotar).`) : "",
      risky ? el("div", { className: "banner bad" },
        el("div", { className: "grow stack" },
          el("div", { className: "t", textContent: `${plan.builds.length === 1 ? "1 build executa" : `${plan.builds.length} builds executam`} código de terceiros` }),
          el("p", { className: "mono", textContent: plan.builds.map((b) => `${b.name}: ${b.commands.join(" && ")}`).join("\n") }),
          el("label", { className: "check" }, consent, el("span", {}, "Entendo que isto executa código de terceiros nesta máquina, em todos os builds deste apply.")))) : "",
      risky ? why : "",
      el("p", { className: "muted" }, "Cancelar não muda nada.")),
    el("div", { className: "actions" }, cancel, go));
  dialog.addEventListener("close", () => dialog.remove());
  document.body.append(dialog);
  dialog.showModal();
  cancel.focus();
}

async function start(thirdParty) {
  view.timedOut = false;
  view.state = "applying";
  view.refocus = "apply";
  draw();
  const reviewedBuilds = reviewed(view.plan);
  const onEvent = (event) => addRow(describe(event));
  try {
    if (rolling()) {
      const done = await invoke("rollback", { from: view.plan.applied ?? "", to: view.plan.remote, reviewedBuilds, thirdParty }, onEvent);
      if (done.outcome === "refused") {
        throw new RollbackRefused(done.reason);
      }
      view.result = done.applied;
    } else {
      view.result = await invoke("apply", { adopt: view.adopt, reviewed: view.plan.remote, reviewedBuilds, thirdParty }, onEvent);
    }
    view.state = "result";
    view.refocus = "result";
  } catch (error) {
    view.error = message(error);
    const refused = error instanceof RollbackRefused || nothingApplied(view.error);
    view.errorTitle = errorTitle(refused);
    view.stop = refused ? "refused" : "broke";
    view.state = "error";
    view.refocus = "error";
  }
  view.unseen = !root.isConnected;
  draw();
}

/** Refused before writing says nothing changed; any other stop may have written part of it. */
function errorTitle(refused) {
  if (rolling()) {
    return refused ? "O rollback não foi feito. Nada mudou." : "O rollback não terminou";
  }
  return refused ? "Nada foi aplicado" : "O apply não terminou";
}

/** The app refused the rollback before writing anything. */
class RollbackRefused extends Error {}

function applyingView() {
  progress = el("ul", { className: "chgs", attrs: { role: "log", "aria-live": "polite", "aria-label": "Andamento do apply" } });
  const box = el("div", { className: "banner info" },
    spinner(),
    el("div", { className: "grow stack" },
      el("div", { className: "t", id: "apply-title", tabIndex: -1, textContent: rolling() ? `Voltando para ${shortSha(view.plan.remote)}: agsync rollback` : "Aplicando: agsync apply" }),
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
  const logNote = el("p", { className: "muted", attrs: { role: "status" } });
  const again = button("Tentar de novo", "btn pri", false, retry);
  again.id = "retry-btn";
  // What needs a decision sits in the red banner, where the eye lands, not after the list.
  const actions = failed
    ? el("div", { className: "actions" }, logButton(logNote), again)
    : "";
  const head = banner(failed ? "bad" : "ok",
    failed ? `${plural(applied.failures, "item falhou", "itens falharam")}; os demais foram aplicados`
      : rolling() ? `Rollback aplicado: de volta a ${shortSha(view.plan.remote)}` : "Aplicado",
    closing(sum), actions);
  if (failed) {
    head.setAttribute("role", "alert");
  }
  const title = head.querySelector(".t");
  title.id = "result-title";
  title.tabIndex = -1;
  const { failed: bad, rest } = splitRows(applied.events);
  const list = (title, rows) => el("section", { className: "panel", attrs: { "aria-label": title } },
    el("header", {}, el("h2", { textContent: title })),
    el("ul", { className: "chgs" }, ...rows.map(resultRow)));
  const restart = applied.mcp_written || applied.hints.length > 0
    ? [banner("info", "Reinicie o agente para as mudanças de MCP valerem", applied.hints.join("\n"))]
    : [];
  return [
    head,
    logNote,
    failed && !rolling() ? el("p", { className: "muted" }, "Tentar de novo lê o plano outra vez: só o que falhou continua nele, e você confirma de novo.") : "",
    ...(failed && rolling() ? rollbackNextStep("partial") : []),
    rolling() && !failed ? el("p", { className: "muted" }, "O check volta a acusar o commit remoto como pendente, até você aplicar de novo pela revisão.") : "",
    ...(bad.length > 0 ? [list("Falhou", bad)] : []),
    ...restart,
    rest.length > 0 ? list(bad.length > 0 ? "O que foi aplicado" : "Resultado por item", rest) : "",
    ...skippedPanel(applied.skipped),
    el("div", { className: "row" }, el("a", { className: "btn", href: "#painel", textContent: "Voltar ao painel" })),
  ];
}
