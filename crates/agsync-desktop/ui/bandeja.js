/**
 * "Bandeja": what the tray icon and its menu show now, the same `TrayView` the app draws the tray
 * with (src/tray.rs). Read from local files only, so it reads again each time the user comes to
 * the screen. The tray never applies: "Revisar pendências" opens the review. "Atualizar agsync"
 * asks first and runs `agsync update`, or updates the app itself with its CLI (`update_app`);
 * installed by Scoop, it only shows `scoop update agsync`.
 */
import { banner, button, el, pill } from "./dom.js";
import { logButton, reportFailure } from "./erro.js";
import { icons, updateAsked, updateDialog, updateProgress } from "./bandeja-estado.js";
import { invoke } from "./ipc.js";

const view = {
  /** loading → ready | error */
  state: "loading",
  /** @type {import("./ipc.js").TrayView | null} */
  data: null,
  error: "",
  slow: false,
};

/** "Iniciar com o sistema": read apart from the tray, so one failing does not hide the other. */
const login = {
  /** @type {boolean | null} null until read */
  on: null,
  busy: false,
  error: "",
};

const root = el("div", { className: "stack bandeja" });
let reads = 0;

const SCREENS = { review: "#revisao", setup: "#init", health: "#saude", panel: "#painel" };
const KIND = { up_to_date: "ok", pending: "warn", update: "info", problem: "bad" };

function message(error) {
  return error instanceof Error ? error.message : String(error);
}

/** The content of the screen, read again each time the user arrives. @param {boolean} entering */
export function mountTray(entering) {
  if (entering || !view.data) {
    refresh();
  } else {
    draw();
  }
  return root;
}

async function refresh() {
  readLogin();
  const mine = ++reads;
  view.state = "loading";
  view.slow = false;
  draw();
  const onSlow = () => {
    if (mine === reads) {
      view.slow = true;
      draw();
    }
  };
  try {
    const data = await invoke("tray", undefined, undefined, { onSlow });
    if (mine !== reads) {
      return;
    }
    view.data = data;
    view.state = "ready";
  } catch (error) {
    if (mine !== reads) {
      return;
    }
    view.error = message(error);
    view.state = "error";
  }
  draw();
  if (view.state === "ready" && updateAsked(location.hash)) {
    openUpdate();
  }
}

function draw() {
  try {
    root.replaceChildren(...content());
  } catch (error) {
    root.replaceChildren(el("p", { textContent: "Esta tela não pôde ser mostrada. Recarregue o app." }));
    reportFailure("tela", error);
  }
}

function content() {
  switch (view.state) {
    case "error":
      return [errorView(), loginPanel()];
    case "ready":
      return readyView(view.data);
    default:
      return [...loadingView(), loginPanel()];
  }
}

function loadingView() {
  const box = el("div", { className: "banner info" },
    el("div", { className: "spin", attrs: { role: "status", "aria-label": "Carregando" } }),
    el("div", { className: "grow stack" },
      el("div", { className: "t" }, "Lendo a bandeja: machine.toml e pending.json"),
      view.slow ? el("p", { className: "muted", textContent: "Ainda lendo… a leitura segue rodando em segundo plano." }) : ""));
  const skeleton = el("div", { className: "panel" },
    el("div", { className: "body stack" }, ...["72%", "54%", "86%"].map((w) => el("div", { className: "sk", style: `width:${w}` }))));
  return [box, skeleton];
}

function errorView() {
  const again = button("Tentar de novo", "btn", false, refresh);
  const logNote = el("p", { className: "muted", attrs: { role: "status" } });
  const box = banner("bad", "Não consegui ler o estado da bandeja", view.error, el("div", { className: "actions" }, logButton(logNote), again));
  box.setAttribute("role", "alert");
  return el("div", { className: "stack" }, box, logNote,
    el("p", { className: "muted" }, "Próximo passo: confira o arquivo citado acima e tente de novo. Se continuar, rode ", el("code", {}, "agsync status"), " no terminal para ver a saída completa."));
}

/** @param {import("./ipc.js").TrayView} data */
function readyView(data) {
  return [
    data.configured ? "" : unconfiguredView(),
    iconsPanel(data),
    menuPanel(data),
    loginPanel(),
  ];
}

async function readLogin() {
  try {
    login.on = await invoke("autostart");
    login.error = "";
  } catch (error) {
    login.error = message(error);
  }
  draw();
}

/** @param {boolean} enabled */
async function setLogin(enabled) {
  login.busy = true;
  login.error = "";
  draw();
  try {
    login.on = await invoke("autostart_set", { enabled });
  } catch (error) {
    login.error = message(error);
  }
  login.busy = false;
  draw();
  document.getElementById("autostart-box")?.focus();
}

function loginPanel() {
  const box = el("input", {
    type: "checkbox",
    id: "autostart-box",
    checked: login.on === true,
    disabled: login.busy || login.on === null,
    attrs: { "aria-describedby": "autostart-hint" },
  });
  box.addEventListener("change", () => setLogin(box.checked));
  const failed = login.error ? banner("bad", "Não consegui ler ou trocar o início com o sistema", login.error) : "";
  return el("section", { className: "panel", attrs: { "aria-label": "Início com o sistema" } },
    el("header", {}, el("h2", { textContent: "Início com o sistema" })),
    el("div", { className: "body stack" },
      el("label", { className: "check" }, box, el("span", { textContent: "Iniciar com o sistema" })),
      el("p", { id: "autostart-hint", className: "muted", textContent: "Ligada, o app abre sozinho no login, só com o ícone na bandeja. Desligada, não fica nenhuma entrada de inicialização." }),
      failed));
}

function unconfiguredView() {
  return el("div", { className: "empty" },
    el("h2", { textContent: "Esta máquina ainda não segue um repo de config" }),
    el("p", {}, "Sem machine.toml, a bandeja só oferece configurar. Próximo passo: configure o repo em Primeiro uso, ou rode ", el("code", {}, "agsync init"), " no terminal."),
    el("a", { className: "btn pri", href: "#init", textContent: "Configurar esta máquina" }));
}

/** @param {import("./ipc.js").TrayView} data */
function iconsPanel(data) {
  const list = icons(data.icon).map((icon) => el("li", { attrs: icon.current ? { "aria-current": "true" } : {} },
    pill(icon.kind, icon.label), icon.current ? el("b", { textContent: " agora" }) : ""));
  return el("section", { className: "panel", attrs: { "aria-label": "Estados do ícone" } },
    el("header", {}, el("h2", { textContent: "Estados do ícone" })),
    el("div", { className: "body stack" },
      el("ul", { className: "row tray-icons" }, ...list),
      el("p", { className: "muted" }, "A bandeja não notifica: só troca o ícone quando o pending.json muda ou o app acha versão nova no latest.json da release. Quem notifica é o ", el("code", {}, "agsync check"), ", uma vez por novidade.")));
}

/** @param {import("./ipc.js").TrayView} data */
function menuPanel(data) {
  const items = data.items.map((item) => {
    if (item.id === "quit") {
      return el("li", { className: "muted" }, `${item.label}: fecha o app e a bandeja`);
    }
    if (item.id === "update") {
      return el("li", {}, button(item.label, "btn", false, openUpdate));
    }
    return el("li", {}, el("a", { className: "btn", href: SCREENS[item.id], textContent: item.label }));
  });
  return el("section", { className: "panel", attrs: { "aria-label": "Menu da bandeja" } },
    el("header", {}, el("h2", { textContent: "Menu (clique direito)" })),
    el("div", { className: "body stack" },
      el("div", { className: "row" }, pill(KIND[data.icon], data.title)),
      data.repo ? el("p", { className: "mono muted", textContent: data.repo }) : "",
      el("ul", { className: "stack tray-menu" }, ...items),
      el("p", { className: "muted", textContent: "Clique simples no ícone abre o painel. Fechar a janela deixa o app na bandeja; só Sair fecha os dois. A bandeja não acessa a rede e nunca aplica: aplicar sempre passa pela Revisão." })));
}

/** Leaves `#bandeja/atualizar`, so going back or reading again does not ask once more. */
function forgetAsked() {
  if (updateAsked(location.hash)) {
    history.replaceState(null, "", "#bandeja");
  }
}

function openUpdate() {
  if (document.querySelector("dialog.dlg[open]")) {
    return;
  }
  const ask = updateDialog(view.data);
  if (!ask) {
    forgetAsked();
    return;
  }
  const result = el("div", { className: "stack", attrs: { role: "status" } });
  const close = button(ask.run ? "Cancelar" : "Fechar", "btn", false, () => dialog.close());
  const go = ask.run ? button("Atualizar", "btn pri", false, () => runUpdate(ask.invoke, result, go, close)) : "";
  const dialog = el("dialog", { className: "dlg", attrs: { "aria-labelledby": "dlg-title", "aria-describedby": "dlg-text" } },
    el("h2", { id: "dlg-title", textContent: ask.title }),
    el("div", { id: "dlg-text", className: "stack" },
      el("p", { textContent: ask.text }),
      ask.command ? el("pre", { className: "cmd", textContent: ask.command }) : "",
      ask.run ? el("p", { className: "muted", textContent: networkNote(ask.invoke) }) : ""),
    result,
    el("div", { className: "actions" }, close, go));
  dialog.addEventListener("close", () => {
    dialog.remove();
    forgetAsked();
  });
  document.body.append(dialog);
  dialog.showModal();
  close.focus();
}

/** What running the update touches, under the question. @param {string} command */
function networkNote(command) {
  if (command === "update_app") {
    return "Usa a rede. O app fecha para instalar e reabre sozinho; Cancelar não muda nada.";
  }
  return "Usa a rede. O app e o check agendado seguem como estão; Cancelar não muda nada.";
}

/**
 * Runs the update `command` asked for: `update_cli` answers with what the CLI printed;
 * `update_app` sends its steps and, once installed, the app quits and reopens.
 */
async function runUpdate(command, result, go, close) {
  go.disabled = true;
  close.disabled = true;
  const app = command === "update_app";
  const step = el("div", { className: "t" }, app ? "Procurando o app novo na release" : "Atualizando: agsync update");
  result.replaceChildren(el("div", { className: "banner info" },
    el("div", { className: "spin", attrs: { role: "status", "aria-label": "Carregando" } }),
    el("div", { className: "grow" }, step)));
  const onStep = app ? (event) => { step.textContent = updateProgress(event); } : undefined;
  try {
    const output = await invoke(command, {}, onStep);
    const done = app ? `Instalado o agsync ${output}; o app reabre na versão nova.` : output;
    result.replaceChildren(banner("ok", "agsync atualizado", done));
    go.remove();
    refresh();
  } catch (error) {
    const logNote = el("p", { className: "muted", attrs: { role: "status" } });
    const next = app
      ? el("p", { className: "muted" }, "Nada foi trocado. Próximo passo: tente de novo mais tarde ou baixe a versão nova (instalador ou AppImage) em https://github.com/Chamoouske/agsync/releases.")
      : el("p", { className: "muted" }, "Próximo passo: tente de novo mais tarde ou rode ", el("code", {}, "agsync update"), " no terminal.");
    result.replaceChildren(banner("bad", "A atualização não terminou", message(error), logButton(logNote)), logNote, next);
    go.disabled = false;
  }
  close.textContent = "Fechar";
  close.disabled = false;
}
