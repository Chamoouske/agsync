import "@fontsource/space-grotesk/latin-600.css";
import "@fontsource/ibm-plex-sans/latin-400.css";
import "@fontsource/ibm-plex-sans/latin-500.css";
import "@fontsource/ibm-plex-sans/latin-600.css";
import "@fontsource/ibm-plex-mono/latin-400.css";
import "@fontsource/ibm-plex-mono/latin-500.css";
import { mountTray } from "./bandeja.js";
import { banner, button, el, pill, withHidden } from "./dom.js";
import { install, logButton, mount, reportFailure, restore } from "./erro.js";
import { mountHistory } from "./historico.js";
import { invoke } from "./ipc.js";
import { leavePanel, mountPanel } from "./painel.js";
import { mountFirstUse } from "./primeiro-uso.js";
import { mountReview } from "./revisao.js";
import { askQuit } from "./sair.js";
import { leaveHealth, mountHealth } from "./saude.js";
import { devScreens, screenFor, screens, visibleScreens } from "./screens.js";

const all = import.meta.env.DEV ? [...screens, ...devScreens] : screens;
const nav = document.getElementById("nav");
const main = document.getElementById("main");
const where = document.getElementById("where");

let status = { state: "loading" };
/** There is a machine.toml: `null` until a read says. "Primeiro uso" is in the menu only while it is `false`. */
let configured = null;
// The first-use assistant is running: its screen stays in the menu after it saved machine.toml.
let wizard = false;

// Whatever nobody catches is logged and shown above the screen, never left as a blank page.
mount(main);
install();

function head(screen) {
  return el("div", { className: "head" },
    el("div", {}, el("h1", { id: "screen-title", textContent: screen.label }), el("p", { textContent: screen.summary })));
}

function statusBanner() {
  if (status.state === "loading") {
    const box = el("div", { className: "banner info" },
      el("div", { className: "spin", role: "status", ariaLabel: "Carregando" }),
      el("div", { className: "grow" }, el("div", { className: "t" }, "Lendo o estado: agsync status")));
    const skeleton = el("div", { className: "panel" },
      el("div", { className: "body stack" }, ...["72%", "54%", "86%"].map((w) => el("div", { className: "sk", style: `width:${w}` }))));
    return [box, skeleton];
  }
  if (status.state === "error") {
    const retry = button("Tentar de novo", "btn", false, reload);
    const logNote = el("p", { className: "muted", attrs: { role: "status" } });
    const failure = banner("bad", "Não consegui ler o estado desta máquina", status.error, el("div", { className: "actions" }, logButton(logNote), retry));
    failure.setAttribute("role", "alert");
    return [failure, logNote];
  }
  return [];
}

function placeholder() {
  return el("div", { className: "empty" },
    el("h2", { textContent: "Tela em construção" }),
    el("p", { textContent: "O conteúdo desta tela chega na issue dela. A casca, a navegação e o padrão visual já valem." }));
}

function swatch(token, use) {
  return el("div", { className: "sw" },
    el("div", { style: `background:var(${token})` }),
    el("p", {}, el("b", { textContent: token }), use));
}

function visual() {
  const colors = [
    ["--accent", "ação principal, foco, seleção"],
    ["--fg", "texto"],
    ["--muted", "texto secundário"],
    ["--line", "bordas, divisores"],
    ["--field-line", "borda dos campos (3:1 com o fundo)"],
    ["--side", "barra lateral, título"],
    ["--ok", "em dia, aplicado"],
    ["--warn", "pendência, manual"],
    ["--bad", "erro, ausente, build"],
    ["--info", "neutro, detectado/pulado"],
  ];
  return [
    el("div", { className: "panel" },
      el("header", {}, el("h2", { textContent: "Cores" })),
      el("div", { className: "body swatches" }, ...colors.map(([t, u]) => swatch(t, u)))),
    el("div", { className: "panel" },
      el("header", {}, el("h2", { textContent: "Tipografia" })),
      el("div", { className: "body stack" },
        el("h1", { textContent: "Space Grotesk 22 · título de tela" }),
        el("h2", { textContent: "Space Grotesk 17 · seção" }),
        el("div", { textContent: "IBM Plex Sans 14 · texto e controles" }),
        el("div", { className: "mono", textContent: "IBM Plex Mono 12.5 · commits, caminhos, nomes de itens, saída de comando" }))),
    el("div", { className: "panel" },
      el("header", {}, el("h2", { textContent: "Componentes" })),
      el("div", { className: "body stack" },
        el("div", { className: "row" },
          button("Primário", "btn pri"), button("Secundário", "btn"), button("Destrutivo", "btn danger"), button("Desabilitado", "btn", true)),
        el("div", { className: "row" },
          pill("ok", "em dia"), pill("warn", "pendente"), pill("bad", "problema"), pill("info", "info"), el("span", { className: "badge", textContent: "9" })),
        banner("ok", "Repo acessível", "main = 8b41d07"),
        banner("warn", "3 mudanças pendentes (8b41d07)"),
        banner("bad", "agsync.yaml inválido", "agsync.yaml linha 4: mcp 'context7': url e command juntos"),
        banner("info", "Voltar para 1c07e9b"))),
  ];
}

function renderTitle() {
  const text = status.state === "ok"
    ? `${status.view.repo} · ${status.view.git_ref}`
    : { loading: "Carregando…", unconfigured: "sem repo" }[status.state] ?? "estado indisponível";
  where.replaceChildren(...withHidden(text));
  where.title = text;
}

function renderScreen(entering) {
  const shown = visibleScreens(all, { configured, wizard });
  const screen = screenFor(location.hash, shown);
  nav.replaceChildren();
  let group = "";
  for (const s of shown) {
    if (s.group !== group) {
      group = s.group;
      nav.append(el("div", { className: "grp", textContent: group }));
    }
    const link = el("a", { href: `#${s.id}`, textContent: s.label });
    if (s.id === screen.id) {
      link.setAttribute("aria-current", "page");
    }
    nav.append(link);
  }
  if (screen.id !== "painel") {
    leavePanel();
  }
  if (screen.id !== "saude") {
    leaveHealth();
  }
  const body = screen.id === "padrao" ? visual()
    : screen.id === "revisao" ? [mountReview(entering)]
      : screen.id === "painel" ? [mountPanel(entering)]
        : screen.id === "init" ? [mountFirstUse()]
          : screen.id === "saude" ? [mountHealth()]
            : screen.id === "historico" ? [mountHistory(entering)]
              : screen.id === "bandeja" ? [mountTray(entering)]
                : [...statusBanner(), placeholder()];
  main.replaceChildren(head(screen), ...body);
  renderTitle();
}

/**
 * Draws the screen. If drawing itself throws, the failure is logged and shown, and the
 * navigation still works. `entering`: the user just arrived on the screen (not a redraw
 * for the same visit).
 */
function render(entering = false) {
  try {
    renderScreen(entering);
  } catch (error) {
    reportFailure("tela", error);
  }
  restore();
}

/** Moves focus to `<main>`, so a screen reader announces the new screen (its name is the `<h1>`). */
function announceScreen() {
  main.focus({ preventScroll: true });
  main.scrollTop = 0;
}

function reload() {
  status = { state: "loading" };
  render();
  announceScreen();
  load();
}

async function load() {
  try {
    status = { state: "ok", view: await invoke("status") };
  } catch (error) {
    // Tauri rejects with the plain text; the mock rejects with an Error, whose String() adds "Error: ".
    status = { state: "error", error: error instanceof Error ? error.message : String(error) };
  }
  render();
}

window.addEventListener("hashchange", () => {
  render(true);
  announceScreen();
});
// A screen that reads the status itself (Revisão e aplicação) tells the title bar what it
// found, so the two never disagree.
window.addEventListener("agsync:status", (event) => {
  status = event.detail;
  renderTitle();
  setConfigured({ ok: true, unconfigured: false }[status.state]);
});

// "Sair" in the tray during an apply: the app shows the window and asks here.
window.addEventListener("agsync:sair", () => askQuit());

window.addEventListener("agsync:wizard", (event) => {
  wizard = event.detail === true;
  render();
});

/** Learns whether the machine has a machine.toml; the menu and the first screen follow it. @param {boolean | undefined} value */
function setConfigured(value) {
  if (value === undefined || value === configured) {
    return;
  }
  configured = value;
  render();
}

/** The first read of the machine: local files only, and the one the Painel makes anyway. */
async function learnConfigured() {
  try {
    const panel = await invoke("panel");
    if (!panel.configured && !location.hash) {
      // Nothing was set up here: the first screen is the assistant, not an empty panel.
      location.hash = "#init";
    }
    setConfigured(panel.configured);
  } catch {
    // The Painel shows its own error; the menu stays as it is.
  }
}
render(true);
// The first screen is up: boot.js can stand down.
window.__agsyncBooted = true;
// That screen's own read is the first one: no need to read the same thing twice.
// The panel reads its own, local, and tells the title bar the same way.
if (!["revisao", "painel", "init"].includes(screenFor(location.hash, visibleScreens(all, { configured, wizard })).id)) {
  load();
}
learnConfigured();

