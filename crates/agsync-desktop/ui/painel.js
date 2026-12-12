/**
 * "Painel": what `agsync status` shows, at a glance. The data comes from the `panel` command,
 * which reads only local files, so the screen can read it again as often as it likes: when the
 * window gets focus, every minute while it is open, and when the user asks (Recarregar). What a
 * check finds on the remote is another thing and uses the network: Verificar agora.
 *
 * There is no file watcher. What the CLI changes shows up on the next focus or within a minute.
 */
import { banner, button, el, pill, withHidden } from "./dom.js";
import { logButton, reportFailure } from "./erro.js";
import { alerts, appliedStamp, clock, counters, describeCheck, invalid, itemStatus, lastCheck, nextCheck, remoteCommit, review, situation, stamp, unchecked } from "./estado.js";
import { invoke } from "./ipc.js";
import { plural, shortSha } from "./plan.js";

/** How often the open panel reads again. */
const REFRESH_MS = 60_000;

const view = {
  /** idle → loading → ready | empty | error */
  state: "idle",
  /** @type {import("./ipc.js").PanelView | null} */
  data: null,
  /** What `data` looked like as text, to redraw only when something changed. */
  key: "",
  error: "",
  /** When the data was read. @type {Date | null} */
  readAt: null,
  /** A check is running. */
  checking: false,
  /** What the last check said, or why it failed. */
  checkNote: "",
  checkError: "",
};

const root = el("div", { className: "stack painel" });
let reads = 0;
let timer = 0;
let open = false;

function message(error) {
  return error instanceof Error ? error.message : String(error);
}

/**
 * The content of the screen. `entering`: the user just arrived, so it is read again, and kept
 * up to date from here until they leave.
 * @param {boolean} entering
 */
export function mountPanel(entering) {
  open = true;
  if (!timer) {
    timer = setInterval(() => refresh({ silent: true }), REFRESH_MS);
  }
  if (entering || view.state === "idle") {
    refresh({ silent: view.data !== null });
  }
  return root;
}

/** The user went to another screen: stop reading. */
export function leavePanel() {
  open = false;
  clearInterval(timer);
  timer = 0;
}

window.addEventListener("focus", () => open && refresh({ silent: true }));
document.addEventListener("visibilitychange", () => {
  if (open && document.visibilityState === "visible") {
    refresh({ silent: true });
  }
});

/**
 * Reads the panel again. `silent`: keep what is on screen meanwhile (no "Lendo…"), and redraw
 * only if something changed, so a read every minute never takes the keyboard away from a button.
 * What the last check said lasts until the next read: only the read right after the check keeps it.
 * @param {{ silent?: boolean, keepNote?: boolean }} [options]
 */
async function refresh({ silent = false, keepNote = false } = {}) {
  if (document.visibilityState === "hidden" && silent) {
    return;
  }
  if (!keepNote && view.checkNote !== "") {
    view.checkNote = "";
    view.key = "";
  }
  const mine = ++reads;
  if (!silent || view.state === "idle") {
    view.state = "loading";
    draw();
  }
  try {
    const data = await invoke("panel");
    if (mine !== reads) {
      return;
    }
    view.readAt = new Date();
    const key = JSON.stringify(data);
    const same = view.state !== "loading" && view.state !== "error" && key === view.key;
    view.data = data;
    view.key = key;
    view.state = data.configured ? "ready" : "empty";
    shareStatus(data);
    if (same) {
      tick();
      return;
    }
  } catch (error) {
    if (mine !== reads) {
      return;
    }
    // Only a new error appears: the same one, minute after minute, is not drawn nor announced again.
    if (view.state === "error" && view.error === message(error)) {
      return;
    }
    view.error = message(error);
    view.state = "error";
    view.key = "";
    window.dispatchEvent(new CustomEvent("agsync:status", { detail: { state: "error", error: view.error } }));
  }
  draw();
}

/** The shell shows the repo in the title bar: tell it what this read found. */
function shareStatus(data) {
  const detail = data.configured
    ? { state: "ok", view: { repo: data.repo.repo, git_ref: data.repo.git_ref } }
    : { state: "unconfigured" };
  window.dispatchEvent(new CustomEvent("agsync:status", { detail }));
}

/** Redraws, and gives the keyboard back to the button it was on. */
function draw() {
  const focused = root.contains(document.activeElement) ? document.activeElement.id : "";
  const scroller = root.parentElement;
  const top = scroller?.scrollTop ?? 0;
  try {
    root.replaceChildren(...content());
  } catch (error) {
    root.replaceChildren(el("p", { textContent: "Esta tela não pôde ser mostrada. Recarregue o app." }));
    reportFailure("tela", error);
  }
  if (scroller) {
    scroller.scrollTop = top;
  }
  if (focused) {
    root.querySelector(`#${focused}`)?.focus({ preventScroll: true });
  }
}

/** The relative times ("há 12 min") move with the clock; only they are rewritten. */
function tick() {
  const now = Date.now();
  for (const node of root.querySelectorAll("[data-ago]")) {
    node.textContent = lastCheck(node.getAttribute("data-ago"), now);
  }
  const read = root.querySelector("#lido");
  if (read && view.readAt) {
    read.textContent = `Dados lidos às ${clock(view.readAt)}`;
  }
  const next = root.querySelector("#proximo");
  if (next && view.data?.repo) {
    next.textContent = nextCheck(view.data.repo.checked_at, view.data.repo.check_interval_minutes, now)?.text ?? "—";
  }
}

function content() {
  switch (view.state) {
    case "loading":
      return loadingView();
    case "error":
      return [errorView()];
    case "empty":
      return emptyView();
    case "ready":
      return readyView(view.data);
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
    el("div", { className: "grow" }, el("div", { className: "t" }, "Lendo o estado: arquivos locais do agsync")));
  const skeleton = el("div", { className: "panel" },
    el("div", { className: "body stack" }, ...["72%", "54%", "86%"].map((w) => el("div", { className: "sk", style: `width:${w}` }))));
  return [box, skeleton];
}

function errorView() {
  const logNote = el("p", { className: "muted", attrs: { role: "status" } });
  const again = button("Tentar de novo", "btn", false, () => refresh());
  const box = banner("bad", "Não consegui ler o estado desta máquina", view.error, el("div", { className: "actions" }, logButton(logNote), again));
  box.setAttribute("role", "alert");
  return el("div", { className: "stack" }, box, logNote,
    el("p", { className: "muted" }, "Próximo passo: corrija o que a mensagem aponta (ex.: agsync.yaml) e use Tentar de novo; se continuar, rode ", el("code", {}, "agsync doctor"), " no terminal."));
}

/** No machine.toml: nothing was set up here. */
function emptyView() {
  return [
    el("div", { className: "empty" },
      el("h2", { textContent: "Esta máquina ainda não foi configurada." }),
      el("p", {}, "Próximo passo: configure o repo em Primeiro uso, ou rode ", el("code", {}, "agsync init"), " no terminal."),
      el("a", { className: "btn pri", href: "#init", textContent: "Ir para Primeiro uso" })),
    agentsPanel(view.data.agents),
  ];
}

function readyView(data) {
  return [toolbar(data), ...banners(data), counterChips(data), repoPanel(data), agentsPanel(data.agents), itemsPanel(data)];
}

/** Recarregar, Verificar agora and Revisar. */
function toolbar(data) {
  const r = review(data);
  const reload = button("Recarregar", "btn", false, () => refresh({ silent: true }));
  reload.id = "btn-recarregar";
  const checkBtn = button(view.checking ? "Verificando…" : "Verificar agora", "btn", view.checking, check);
  checkBtn.id = "btn-verificar";
  // The reason is in plain sight, and tied to the button, so it is not only a dimmed button.
  const reason = el("span", { id: "motivo-revisar", className: "muted", textContent: r.enabled ? "" : r.reason });
  const revisar = button(r.label, "btn pri", !r.enabled, () => {
    location.hash = "#revisao";
  });
  revisar.id = "btn-revisar";
  if (!r.enabled) {
    revisar.setAttribute("aria-describedby", "motivo-revisar");
    revisar.title = r.reason;
  }
  return el("div", { className: "toolbar" },
    el("div", { className: "row" }, el("span", { id: "lido", className: "muted", textContent: view.readAt ? `Dados lidos às ${clock(view.readAt)}` : "" }), reload),
    el("div", { className: "row" }, checkBtn, revisar, reason));
}

/** The banner of the state of the repo, the alerts, and what the last check said. */
function banners(data) {
  const out = [];
  const bad = invalid(data);
  const when = data.repo?.checked_at;
  const checked = el("span", { className: "muted" }, "Última verificação: ", el("span", { attrs: { "data-ago": when ?? "" }, title: stamp(when) ?? "" }, lastCheck(when, Date.now())));
  if (bad) {
    const box = banner("bad", `agsync.yaml inválido no commit ${shortSha(bad.commit)}`, bad.reason);
    box.setAttribute("role", "alert");
    box.querySelector(".grow").append(
      el("p", { className: "muted" }, "Nada pode ser aplicado até corrigir. Próximo passo: corrija o agsync.yaml no repo e use Verificar agora; para o diagnóstico completo, rode ", el("code", {}, "agsync doctor"), " no terminal."),
      el("p", {}, checked));
    out.push(box);
  } else if (data.changes > 0) {
    const box = banner("warn", `${plural(data.changes, "mudança pendente", "mudanças pendentes")} no commit ${remoteCommit(data) ?? "?"}`);
    box.querySelector(".grow").append(el("p", {}, checked));
    for (const alert of alerts(data)) {
      box.querySelector(".grow").append(el("p", { className: alert.kind === "bad" ? "alert-bad" : "" }, alert.text));
    }
    out.push(box);
  } else if (unchecked(data)) {
    const box = banner("info", "Nenhum check leu o repo ainda", "Use Verificar agora para ver o que há de novo no repo.");
    box.querySelector(".grow").append(el("p", {}, checked));
    out.push(box);
  } else {
    const box = banner("ok", "Em dia. Nada a revisar.");
    box.querySelector(".grow").append(el("p", {}, checked));
    for (const alert of alerts(data)) {
      box.querySelector(".grow").append(el("p", {}, alert.text));
    }
    out.push(box);
  }
  if (view.checkError) {
    const note = el("p", { className: "muted", attrs: { role: "status" } });
    const failure = banner("bad", "Não consegui verificar", view.checkError, el("div", { className: "actions" }, logButton(note)));
    failure.setAttribute("role", "alert");
    failure.querySelector(".grow").append(el("p", { className: "muted" }, "Próximo passo: confira a rede e o acesso ao repo e use Verificar agora de novo. Se continuar, rode ", el("code", {}, "agsync check"), " no terminal."), note);
    out.push(failure);
  }
  if (view.checkNote) {
    out.push(el("p", { className: "muted", attrs: { role: "status" } }, view.checkNote));
  }
  if (view.checking) {
    out.push(el("div", { className: "banner info" }, spinner(), el("div", { className: "grow" }, el("div", { className: "t" }, "Verificando o repo: agsync check"))));
  }
  return out;
}

function counterChips(data) {
  return el("div", { className: "chips", attrs: { "aria-label": "Contadores" } },
    ...counters(data).map((c) => {
      const label = `${c.count} ${c.label}`;
      return c.to && c.count > 0
        ? el("a", { className: "chip", href: c.to, textContent: label })
        : el("span", { className: "chip off", textContent: label });
    }));
}

/** One labelled value of the repo panel. */
function row(label, ...value) {
  return el("div", { className: "kv" }, el("dt", { textContent: label }), el("dd", {}, ...value.flat()));
}

function repoPanel(data) {
  const repo = data.repo;
  const s = situation(data);
  const remote = repo.remote
    ? el("span", { className: "mono", textContent: shortSha(repo.remote), title: repo.remote })
    : el("span", { className: "muted", textContent: "—" });
  const next = nextCheck(repo.checked_at, repo.check_interval_minutes, Date.now());
  const appliedAt = appliedStamp(repo.applied_at);
  return el("section", { className: "panel", attrs: { "aria-label": "Repositório" } },
    el("header", {}, el("h2", { textContent: "Repositório" }), s ? pill(s.kind, s.label) : ""),
    el("dl", { className: "body kvs" },
      row("Repo", el("span", { className: "mono", title: repo.repo }, ...withHidden(repo.repo))),
      row("Ref", el("span", { className: "mono", textContent: repo.git_ref })),
      row("Perfis", repo.profiles.length > 0 ? repo.profiles.map((p) => pill("info", p)) : el("span", { className: "muted", textContent: "nenhum" })),
      row("Commit aplicado", repo.applied ? [el("span", { className: "mono", textContent: shortSha(repo.applied), title: repo.applied }), appliedAt ? el("span", { className: "muted", textContent: ` · ${appliedAt}` }) : ""] : el("span", { className: "muted", textContent: "nada aplicado ainda" })),
      row("Commit remoto", remote),
      row("Próximo check", el("span", { id: "proximo", textContent: next?.text ?? "—" }), el("span", { className: "muted", textContent: ` · a cada ${repo.check_interval_minutes} min` }))));
}

function agentsPanel(agents) {
  return el("section", { className: "panel", attrs: { "aria-label": "Agentes" } },
    el("header", {}, el("h2", { textContent: "Agentes" })),
    el("ul", { className: "chgs" }, ...agents.map((a) =>
      el("li", { className: "agent" },
        el("span", { className: "mono nm", textContent: a.name }),
        a.detected ? pill("ok", "detectado") : pill("info", "não detectado"),
        a.reason ? el("span", { className: "muted", textContent: a.reason }) : ""))));
}

function itemsPanel(data) {
  const body = data.items.length === 0
    ? el("p", { className: "body muted", textContent: "Nenhum item gerenciado ainda: o agsync ainda não escreveu nada nos agentes." })
    : el("table", { className: "items" },
      el("thead", {}, el("tr", {}, ...["Item", "Tipo", "Agentes", "Situação"].map((h) => el("th", { scope: "col", textContent: h })))),
      el("tbody", {}, ...data.items.map((item) => {
        const st = itemStatus(item);
        return el("tr", {},
          el("td", { className: "mono nm", textContent: item.name }),
          el("td", { className: "muted", textContent: item.kind }),
          el("td", { className: "mono", textContent: item.agents.join(", ") }),
          el("td", {}, pill(st.kind, st.label), item.reason ? el("span", { className: "muted", textContent: ` ${item.reason}` }) : ""));
      })));
  return el("section", { className: "panel", attrs: { "aria-label": "Itens gerenciados" } },
    el("header", {}, el("h2", { textContent: "Itens gerenciados" })),
    body);
}

/** Verificar agora: runs the check (network), then reads the panel again. */
async function check() {
  if (view.checking) {
    return;
  }
  view.checking = true;
  view.checkNote = "";
  view.checkError = "";
  draw();
  try {
    const said = describeCheck(await invoke("check_now"));
    view.checkNote = said.note;
    view.checkError = said.problem ?? "";
  } catch (error) {
    view.checkError = message(error);
  }
  view.checking = false;
  view.state = "ready";
  await refresh({ silent: true, keepNote: true });
  draw();
  // The button was disabled while the check ran, so the keyboard left it: give it back.
  root.querySelector("#btn-verificar")?.focus({ preventScroll: true });
}
