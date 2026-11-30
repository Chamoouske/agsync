/**
 * "Primeiro uso", steps 3 to 5: the periodic check, the shell hook and the first apply. They run
 * after `machine.toml` is written, and none of them stops the assistant: a failure is a warning
 * with what to run in the terminal, and the next step comes anyway. The schedule and the hook are
 * installed only when the user asks, and the hook only in the shells marked.
 */
import { banner, button, el } from "./dom.js";
import { hookSummary, lastStep, scheduleSummary, schedulerNote } from "./assistente.js";
import { invoke } from "./ipc.js";

function message(error) {
  return error instanceof Error ? error.message : String(error);
}

/** The head of a step: its title, which takes the focus, and its caption. */
function head(title, lead, ...more) {
  return [
    el("header", {}, el("h2", { id: "titulo-passo", textContent: title, tabIndex: -1 })),
    el("div", { className: "body stack" }, el("p", { className: "step-lead", textContent: lead }), ...more),
  ];
}

function panel(label, [header, body]) {
  return el("section", { className: "panel", attrs: { "aria-label": label } }, header, body);
}

function working(text) {
  return el("div", { className: "banner info" },
    el("div", { className: "spin", attrs: { role: "status", "aria-label": "Carregando" } }),
    el("div", { className: "grow" }, el("div", { className: "t" }, text)));
}

/**
 * The three last steps. `redraw(focus)` draws the screen again, `next()` goes to the following
 * step and `finish(hash)` ends the assistant and goes to a screen.
 * @param {{ redraw: (focus?: string) => void, next: () => void, finish: (hash: string) => void }} screen
 */
export function laterSteps({ redraw, next, finish }) {
  const fresh = () => ({
    schedule: { status: "idle", answer: null },
    shells: { status: "idle", list: [], marked: new Set(), failure: "" },
    hook: { status: "idle", results: [], failure: "" },
  });
  let state = fresh();

  /** Step 3: asks nothing until the button, then registers the check of the CLI. */
  async function schedule() {
    state.schedule = { status: "running", answer: null };
    redraw("titulo-passo");
    try {
      state.schedule = { status: "done", answer: await invoke("init_schedule") };
    } catch (error) {
      state.schedule = { status: "done", answer: { status: "failed", reason: message(error) } };
    }
    redraw("titulo-passo");
  }

  function scheduleStep() {
    const { status, answer } = state.schedule;
    const summary = answer ? scheduleSummary(answer) : null;
    const body = [];
    if (status === "running") {
      body.push(working("Agendando o check…"));
    } else if (summary?.ok) {
      const box = banner("ok", summary.title, summary.detail || undefined);
      box.setAttribute("role", "status");
      body.push(box);
    } else if (summary) {
      const box = banner("warn", summary.title, summary.detail);
      box.setAttribute("role", "alert");
      body.push(box);
    }
    const retry = button(summary ? "Tentar de novo" : "Agendar check", summary ? "btn" : "btn pri", status === "running", schedule);
    const go = button(summary ? "Continuar" : "Pular", summary?.ok ? "btn pri" : "btn", status === "running", next);
    return panel("Agendamento", head("Agendamento", "Registra o check periódico desta máquina.",
      el("p", { className: "muted", textContent: schedulerNote(navigator.userAgent) }), ...body,
      el("div", { className: "actions" }, ...(summary?.ok ? [go] : [retry, go]))));
  }

  /** Step 4, on entering: reads which shells have a profile to change. */
  async function loadShells() {
    state.shells = { ...fresh().shells, status: "loading" };
    redraw("titulo-passo");
    try {
      state.shells = { ...state.shells, status: "done", list: await invoke("init_shells") };
    } catch (error) {
      state.shells = { ...state.shells, status: "failed", failure: message(error) };
    }
    redraw("titulo-passo");
  }

  async function install() {
    const names = [...state.shells.marked];
    state.hook = { status: "running", results: [], failure: "" };
    redraw("titulo-passo");
    try {
      state.hook = { status: "done", results: await invoke("init_hook", { shells: names }), failure: "" };
    } catch (error) {
      state.hook = { status: "failed", results: [], failure: message(error) };
    }
    redraw("titulo-passo");
  }

  function shellChoice(shell, i) {
    const id = `shell-${i}`;
    const box = el("input", { id, type: "checkbox", checked: shell.hooked || state.shells.marked.has(shell.shell), disabled: shell.hooked || state.hook.status !== "idle",
      onchange: () => {
        box.checked ? state.shells.marked.add(shell.shell) : state.shells.marked.delete(shell.shell);
        redraw(id);
      } });
    return el("li", {}, el("label", { className: "check", htmlFor: id }, box,
      el("span", {}, el("span", { textContent: shell.shell }), shell.hooked ? el("span", { className: "muted", textContent: " (já tem o hook)" }) : "",
        el("span", { className: "mono muted block", textContent: shell.profile }))));
  }

  function hookStep() {
    const { shells, hook } = state;
    const body = [];
    if (shells.status === "loading") {
      body.push(working("Procurando os perfis de shell…"));
    } else if (shells.status === "failed") {
      const box = banner("warn", "Não foi possível ler os perfis de shell. Siga e rode agsync hook install no terminal.", shells.failure);
      box.setAttribute("role", "alert");
      body.push(box);
    } else if (shells.list.length === 0) {
      body.push(el("p", { className: "muted", textContent: "Nenhum shell com perfil foi encontrado nesta máquina. Dá para seguir." }));
    } else {
      body.push(el("p", { textContent: `Backup do perfil em ${shells.list[0].backups}. Sem desfazer nesta versão; a remoção vem com a desinstalação.` }),
        el("fieldset", { className: "field" }, el("legend", { textContent: "Shells desta máquina" }),
          el("ul", { className: "plain" }, ...shells.list.map(shellChoice))));
    }
    if (hook.status === "running") {
      body.push(working("Instalando o hook…"));
    }
    if (hook.status === "failed") {
      const box = banner("warn", "Não foi possível instalar o hook. Rode agsync hook install no terminal para tentar de novo.", hook.failure);
      box.setAttribute("role", "alert");
      body.push(box);
    }
    if (hook.status === "done") {
      const lines = hookSummary(hook.results);
      const worst = lines.some((l) => !l.ok);
      const box = banner(worst ? "warn" : "ok", worst ? "O hook não entrou em todos os perfis. Rode agsync hook install no terminal para tentar de novo." : "Hook instalado.");
      box.setAttribute("role", worst ? "alert" : "status");
      box.querySelector(".grow").append(el("ul", { className: "plain" }, ...lines.map((l) => el("li", { className: "mono", textContent: l.text }))));
      body.push(box);
    }
    const busy = shells.status === "loading" || hook.status === "running";
    const canInstall = shells.status === "done" && hook.status === "idle" && shells.marked.size > 0;
    const nothingToInstall = shells.status === "failed" || (shells.status === "done" && shells.list.length === 0);
    const actions = (hook.status === "idle" || hook.status === "running") && !nothingToInstall
      ? [button("Instalar hook", "btn pri", busy || !canInstall, install), button("Pular", "btn", busy, next)]
      : [button("Continuar", "btn pri", false, next)];
    return panel("Hook de shell", head("Hook de shell", "Adiciona o hook do agsync ao perfil do seu shell.", ...body,
      el("div", { className: "actions" }, ...actions)));
  }

  /** Step 5: the first apply is the Revisão screen's, never done here behind the user's back. */
  function lastStepView(repoRead) {
    const last = lastStep(repoRead);
    const actions = last.review
      ? [button("Revisar e aplicar", "btn pri", false, () => finish("#revisao")), button("Pular por agora", "btn", false, () => finish("#painel"))]
      : [button("Ir para o painel", "btn pri", false, () => finish("#painel"))];
    return panel("Primeiro apply", head("Primeiro apply", last.text, el("div", { className: "actions" }, ...actions)));
  }

  return {
    schedule: scheduleStep,
    hook: hookStep,
    last: lastStepView,
    /** Called when step 4 opens. */
    enterHook: loadShells,
    reset: () => { state = fresh(); },
  };
}
