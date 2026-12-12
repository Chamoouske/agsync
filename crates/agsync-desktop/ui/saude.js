/**
 * "Saúde e segredos", the doctor half (the secrets are in saude-segredos.js): what `agsync doctor` finds, one line per check with its
 * level, when it ran and the fix the app can do itself ("Reinstalar agendamento"). The doctor
 * uses the network, so it runs when the user asks, not by itself when the screen opens; until
 * then the screen says it has not run. What it showed stays when the user goes to another screen.
 */
import { banner, button, el, pill } from "./dom.js";
import { logButton, reportFailure } from "./erro.js";
import { fixLabel, fixOf, levelOf, reinstallSummary, summary } from "./diagnostico.js";
import { ago } from "./estado.js";
import { invoke, logFailure, TimeoutError } from "./ipc.js";
import { define, leaveSecrets, mountSecrets } from "./saude-segredos.js";

/** How often "há 3 min" is rewritten while the screen is open. */
const TICK_MS = 30_000;

const view = {
  /** idle → loading → ready | error */
  state: "idle",
  /** @type {import("./ipc.js").Health | null} */
  health: null,
  error: "",
  /** The doctor is slow: say it is still working. */
  slow: false,
  /** "Reinstalar agendamento" is running. */
  fixing: false,
  /** What the last reinstall said. @type {{ ok: boolean, title: string, next: string } | null} */
  note: null,
};

const root = el("div", { className: "stack saude" });
let timer = 0;

function message(error) {
  return error instanceof Error ? error.message : String(error);
}

/** The content of the screen: the doctor, then the secrets. */
export function mountHealth() {
  if (!timer) {
    timer = setInterval(tick, TICK_MS);
  }
  draw();
  return el("div", { className: "stack" }, root, mountSecrets());
}

/** The user went to another screen: stop the clock, and leave no secret value in the page. */
export function leaveHealth() {
  clearInterval(timer);
  timer = 0;
  leaveSecrets();
}

/**
 * Runs the doctor. Its button is disabled meanwhile, so the keyboard waits on the screen; then it
 * goes back to the button, or to the error when the doctor could not run.
 */
async function run() {
  view.state = "loading";
  view.slow = false;
  view.note = null;
  draw("rodar");
  try {
    view.health = await invoke("health", undefined, undefined, { onSlow: () => { view.slow = true; draw(); } });
    view.state = "ready";
  } catch (error) {
    view.error = message(error);
    view.state = "error";
  }
  draw(view.state === "error" ? "erro-diagnostico" : "rodar");
}

/**
 * Registers the schedule again, then shows what the doctor says now. A failure shows what it
 * means and its output goes to the app log: the core logs its own answers and errors (strings),
 * `invoke` a timeout, and this an `Error` thrown in the window.
 */
async function reinstall(row) {
  view.fixing = true;
  view.note = null;
  draw(`linha-${row}`);
  try {
    const answer = await invoke("reinstall_schedule");
    view.health = answer.health;
    view.note = reinstallSummary(answer.scheduling);
  } catch (error) {
    if (error instanceof Error && !(error instanceof TimeoutError)) {
      logFailure("reinstall_schedule", error.message, error.stack);
    }
    view.note = reinstallSummary({ status: "failed", reason: message(error) });
  }
  view.fixing = false;
  // The fix is gone from a line that got fixed: the keyboard goes to the line, not to the top.
  draw(`corrigir-${row}`);
}

/**
 * Redraws, and gives the keyboard back to the control it was on (`fallback` if that one is gone).
 * A disabled control cannot hold it: with `fallback` and nothing usable, it goes to the screen
 * (`<main>`, named by its title) instead of being lost on the body. Focus elsewhere, as in the
 * secrets form, stays where it is.
 */
function draw(fallback = "") {
  const active = document.activeElement;
  const ours = root.contains(active);
  const free = ours || !active || active === document.body || active === root.closest("main");
  const focused = ours ? active.id : "";
  try {
    root.replaceChildren(...content());
  } catch (error) {
    root.replaceChildren(el("p", { textContent: "Esta tela não pôde ser mostrada. Recarregue o app." }));
    reportFailure("tela", error);
  }
  if (!free) {
    return;
  }
  const usable = (id) => {
    const node = id ? root.querySelector(`#${id}`) : null;
    return node && !node.disabled ? node : null;
  };
  const target = [focused, fallback, fallback.replace("corrigir-", "linha-")].map(usable).find(Boolean);
  if (target) {
    target.focus({ preventScroll: true });
  } else if (fallback) {
    root.closest("main")?.focus({ preventScroll: true });
  }
}

/** The relative time moves with the clock; only it is rewritten. */
function tick() {
  for (const node of root.querySelectorAll("[data-ago]")) {
    node.textContent = ago(node.getAttribute("data-ago"), Date.now()) ?? "";
  }
}

function content() {
  const busy = view.state === "loading" || view.fixing;
  const run_ = button("Rodar diagnóstico", view.state === "idle" ? "btn pri" : "btn", busy, run);
  run_.id = "rodar";
  const bar = el("div", { className: "actions" }, run_);
  switch (view.state) {
    case "loading":
      return [loadingView(), bar];
    case "error":
      return [errorView(), bar];
    case "ready":
      return [...readyView(view.health), bar];
    default:
      return [idleView(), bar];
  }
}

function idleView() {
  return el("div", { className: "empty" },
    el("h2", { textContent: "O diagnóstico ainda não rodou" }),
    el("p", {}, "Ele confere o repo, o git, os agentes, o arquivo de segredos, o agendamento e o agsync.yaml. É o mesmo ", el("code", {}, "agsync doctor"), " do terminal e usa a rede, por isso só roda quando você pede."));
}

function loadingView() {
  const text = view.slow ? "Ainda rodando: o diagnóstico consulta o repo pela rede. Pode levar mais um pouco." : "Rodando o diagnóstico… (agsync doctor)";
  return el("div", { className: "banner info" },
    el("div", { className: "spin", attrs: { role: "status", "aria-label": "Carregando" } }),
    el("div", { className: "grow" }, el("div", { className: "t" }, text)));
}

function errorView() {
  const logNote = el("p", { className: "muted", attrs: { role: "status" } });
  const box = banner("bad", "Não consegui rodar o diagnóstico", view.error, el("div", { className: "actions" }, logButton(logNote)));
  box.id = "erro-diagnostico";
  box.tabIndex = -1;
  box.setAttribute("role", "alert");
  return el("div", { className: "stack" }, box, logNote,
    el("p", { className: "muted" }, "Próximo passo: use Rodar diagnóstico de novo."));
}

/** @param {import("./ipc.js").Health} health */
function readyView({ report, ran_at, schedule_checked }) {
  const found = summary(report, schedule_checked);
  const box = banner(found.kind, found.text);
  box.setAttribute("role", "status");
  const parts = [box];
  if (view.fixing) {
    parts.push(el("div", { className: "banner info" },
      el("div", { className: "spin", attrs: { role: "status", "aria-label": "Carregando" } }),
      el("div", { className: "grow" }, el("div", { className: "t" }, "Reinstalando o agendamento…"))));
  }
  if (report.error) {
    const stopped = banner("bad", "O diagnóstico parou com um erro", report.error);
    stopped.setAttribute("role", "alert");
    parts.push(stopped);
  }
  if (view.note) {
    parts.push(noteView(view.note));
  }
  const rows = report.checks.map((check, i) => row(check, i, ran_at));
  parts.push(el("section", { className: "panel", attrs: { "aria-label": "Verificações" } },
    el("header", {}, el("h2", { textContent: "Verificações" }),
      el("span", { className: "muted" }, "Rodado ", agoNode(ran_at))),
    el("div", { className: "body" }, rows.length > 0 ? el("ul", { className: "plain stack" }, ...rows) : el("p", { className: "muted", textContent: "O diagnóstico não achou nada para conferir." }))));
  return parts;
}

/** What the last reinstall said; a failure has its next step and opens the log. @param {{ ok: boolean, title: string, next: string }} note */
function noteView({ ok, title, next }) {
  if (ok) {
    const done = banner("ok", title);
    done.setAttribute("role", "status");
    return done;
  }
  const logNote = el("p", { className: "muted", attrs: { role: "status" } });
  const failed = banner("warn", title, undefined, el("div", { className: "actions" }, logButton(logNote)));
  failed.setAttribute("role", "alert");
  failed.querySelector(".grow").append(el("p", { className: "muted" }, next), logNote);
  return failed;
}

/** @param {{ level: string, text: string, fix?: string }} check @param {number} i @param {string} ranAt */
function row(check, i, ranAt) {
  const level = levelOf(check.level);
  const label = fixLabel(check.fix);
  const found = fixOf(check.fix);
  // "Definir segredo" only takes the user to the form: the secret is typed there, never here.
  const act = found?.kind === "secret" ? () => define(found.name) : () => reinstall(i);
  const fix = label ? button(label, "btn", view.fixing, act) : "";
  if (fix) {
    fix.id = `corrigir-${i}`;
  }
  return el("li", { className: "row", id: `linha-${i}`, tabIndex: -1 }, pill(level.pill, level.label),
    el("span", { className: "mono grow", textContent: check.text }), el("span", { className: "muted" }, agoNode(ranAt)), fix);
}

/** "há 3 min", rewritten by the clock. */
function agoNode(iso) {
  return el("span", { attrs: { "data-ago": iso }, textContent: ago(iso, Date.now()) ?? "" });
}
