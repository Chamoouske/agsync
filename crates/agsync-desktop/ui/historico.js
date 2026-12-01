/**
 * "Histórico e rollback": the commit applied, the one before it (the target of `agsync
 * rollback`), the backups agsync took and the recent lines of check.log. Read from local files
 * only, so it reads again each time the user comes to the screen. The screen never applies:
 * "Voltar para o anterior" opens the review of the previous commit.
 */
import { banner, button, el, pill } from "./dom.js";
import { logButton, reportFailure } from "./erro.js";
import { ago, stamp } from "./estado.js";
import { invoke } from "./ipc.js";
import { backupOwner, backupsNote, checkLevel, commitDate, itemsText, partial, rollback } from "./linha-do-tempo.js";
import { shortSha } from "./plan.js";

/** The review does not show a rollback yet (PER-49 B): the button stays off, with the terminal command. */
const ROLLBACK_IN_REVIEW = false;

const view = {
  /** loading → ready | error */
  state: "loading",
  /** @type {import("./ipc.js").HistoryView | null} */
  data: null,
  error: "",
  slow: false,
  /** What "Mostrar" or "Abrir pasta" said. @type {{ ok: boolean, text: string } | null} */
  note: null,
};

const root = el("div", { className: "stack historico" });
let reads = 0;

function message(error) {
  return error instanceof Error ? error.message : String(error);
}

/** The content of the screen, read again each time the user arrives. @param {boolean} entering */
export function mountHistory(entering) {
  if (entering || !view.data) {
    refresh();
  } else {
    draw();
  }
  return root;
}

async function refresh() {
  const mine = ++reads;
  view.state = "loading";
  view.slow = false;
  view.note = null;
  draw();
  const onSlow = () => {
    if (mine === reads) {
      view.slow = true;
      draw();
    }
  };
  try {
    const data = await invoke("history", undefined, undefined, { onSlow });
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
}

function draw(focus = "") {
  try {
    root.replaceChildren(...content());
  } catch (error) {
    root.replaceChildren(el("p", { textContent: "Esta tela não pôde ser mostrada. Recarregue o app." }));
    reportFailure("tela", error);
  }
  if (focus) {
    root.querySelector(`#${focus}`)?.focus({ preventScroll: true });
  }
}

function content() {
  switch (view.state) {
    case "error":
      return [errorView()];
    case "ready":
      return view.data.configured ? readyView(view.data) : [unconfiguredView()];
    default:
      return loadingView();
  }
}

function loadingView() {
  const box = el("div", { className: "banner info" },
    el("div", { className: "spin", attrs: { role: "status", "aria-label": "Carregando" } }),
    el("div", { className: "grow stack" },
      el("div", { className: "t" }, "Lendo o histórico: state.json, backups e check.log"),
      view.slow ? el("p", { className: "muted", textContent: "Ainda lendo… a leitura segue rodando em segundo plano." }) : ""));
  const skeleton = el("div", { className: "panel" },
    el("div", { className: "body stack" }, ...["72%", "54%", "86%"].map((w) => el("div", { className: "sk", style: `width:${w}` }))));
  return [box, skeleton];
}

function errorView() {
  const again = button("Tentar de novo", "btn", false, refresh);
  again.id = "retry-btn";
  const logNote = el("p", { className: "muted", attrs: { role: "status" } });
  const box = banner("bad", "Não consegui ler o histórico", view.error, el("div", { className: "actions" }, logButton(logNote), again));
  box.setAttribute("role", "alert");
  return el("div", { className: "stack" }, box, logNote,
    el("p", { className: "muted" }, "Próximo passo: confira o arquivo citado acima e tente de novo. Se continuar, rode ", el("code", {}, "agsync status"), " no terminal para ver a saída completa."));
}

function unconfiguredView() {
  return el("div", { className: "empty" },
    el("h2", { textContent: "Esta máquina ainda não foi configurada." }),
    el("p", {}, "O histórico começa no primeiro apply. Próximo passo: configure o repo em Primeiro uso, ou rode ", el("code", {}, "agsync init"), " no terminal."),
    el("a", { className: "btn pri", href: "#init", textContent: "Ir para Primeiro uso" }));
}

/** @param {import("./ipc.js").HistoryView} data */
function readyView(data) {
  const parts = [timelinePanel(data), backupsPanel(data), checksPanel(data)];
  if (view.note) {
    const note = banner(view.note.ok ? "info" : "bad", view.note.text);
    note.setAttribute("role", view.note.ok ? "status" : "alert");
    parts.splice(2, 0, note);
  }
  return parts;
}

function sha(commit) {
  return el("code", { className: "mono", title: commit.sha, textContent: shortSha(commit.sha) });
}

function when(iso) {
  return el("span", { className: "muted", title: iso ? "Data do commit no git" : "O commit não está no cache de snapshots com a data", textContent: commitDate(iso) });
}

/** @param {import("./ipc.js").HistoryView} data */
function timelinePanel(data) {
  const rows = [];
  if (data.current) {
    rows.push(el("li", { className: "res" }, pill("ok", "aplicado"),
      el("div", { className: "what" }, sha(data.current), when(data.current.committed_at), el("span", { textContent: `${itemsText(data.items, data.agents)} nesta máquina` }))));
  } else {
    const text = data.items > 0
      ? `Nenhum apply terminou sem falhas ainda, mas o agsync já escreveu ${itemsText(data.items, data.agents)}.`
      : "Nada aplicado ainda: o histórico começa no primeiro apply.";
    rows.push(el("li", { className: "res" }, pill("info", "aplicado"),
      el("div", { className: "what" }, el("span", { className: "muted", textContent: text }))));
  }
  if (data.previous) {
    const same = partial(data);
    rows.push(el("li", { className: "res" }, pill("info", "anterior"),
      el("div", { className: "what" }, sha(data.previous), when(data.previous.committed_at),
        same ? el("span", { className: "muted", textContent: "O mesmo commit: o último apply terminou com falhas, e o rollback aplica este commit de novo para desfazer o que ele mudou." }) : "")));
  } else if (data.current) {
    rows.push(el("li", { className: "res" }, pill("info", "anterior"),
      el("div", { className: "what" }, el("span", { className: "muted", textContent: "Sem commit anterior." }))));
  }
  const r = rollback(data, ROLLBACK_IN_REVIEW);
  const back = button(r.label, "btn", !r.enabled, () => {
    location.hash = "#revisao";
  });
  back.id = "btn-voltar";
  const reason = el("span", { id: "motivo-voltar", className: "muted", textContent: r.reason });
  if (!r.enabled) {
    back.setAttribute("aria-describedby", "motivo-voltar");
    back.title = r.reason;
  }
  return el("section", { className: "panel", attrs: { "aria-label": "Linha do tempo" } },
    el("header", {}, el("h2", { textContent: "Linha do tempo" }), el("span", { className: "muted", textContent: "datas do commit no git" })),
    el("ul", { className: "chgs" }, ...rows),
    el("div", { className: "body stack" },
      el("div", { className: "row" }, back, reason),
      el("p", { className: "muted" }, "Voltar abre a Revisão com o plano do commit anterior: nada é aplicado sem você confirmar lá. Depois do rollback, o check volta a acusar o commit remoto como pendente até o próximo apply.")));
}

/** @param {import("./ipc.js").HistoryView} data */
function backupsPanel(data) {
  const open = button("Abrir pasta", "btn", false, openFolder);
  open.id = "btn-abrir-pasta";
  const cut = backupsNote(data);
  const body = data.backups.length === 0
    ? el("p", { className: "body muted", textContent: "Nenhum backup ainda: o agsync faz um antes de mudar a configuração de um agente." })
    : el("table", { className: "items" },
      el("thead", {}, el("tr", {}, ...["Data", "Agente", "Arquivo", ""].map((h) => el("th", { scope: "col", textContent: h })))),
      el("tbody", {}, ...data.backups.map((b, i) => {
        const show = button("Mostrar", "btn", false, () => showBackup(b.name, i));
        show.id = `mostrar-${i}`;
        show.setAttribute("aria-label", `Mostrar ${b.file} na pasta`);
        return el("tr", {},
          el("td", { className: "muted", title: b.taken_at ?? "", textContent: stamp(b.taken_at) ?? "—" }),
          el("td", { className: "mono", textContent: backupOwner(b) }),
          el("td", { className: "mono nm", title: b.name, textContent: b.file }),
          el("td", {}, show));
      })));
  return el("section", { className: "panel", attrs: { "aria-label": "Backups" } },
    el("header", {}, el("h2", { textContent: "Backups" }), open),
    body,
    el("div", { className: "body stack" },
      cut ? el("p", { className: "muted", textContent: cut }) : "",
      el("p", { className: "muted" }, "Pasta: ", el("code", { className: "mono", textContent: data.backups_dir }), ". O rollback não copia backups de volta: para restaurar um arquivo à mão, copie-o por cima do original com o agente fechado.")));
}

/** @param {import("./ipc.js").HistoryView} data */
function checksPanel(data) {
  const body = data.checks.length === 0
    ? el("p", { className: "body muted", textContent: "Nenhuma verificação registrada ainda no check.log." })
    : el("ul", { className: "chgs" }, ...data.checks.map((c) => {
      const level = checkLevel(c.level);
      return el("li", { className: "res" }, pill(level.pill, level.label),
        el("div", { className: "what" },
          el("span", { className: "mono", textContent: c.text }),
          c.at ? el("span", { className: "muted", title: stamp(c.at) ?? "", textContent: ago(c.at, Date.now()) ?? "" }) : ""));
    }));
  return el("section", { className: "panel", attrs: { "aria-label": "Verificações recentes" } },
    el("header", {}, el("h2", { textContent: "Verificações recentes" }), el("span", { className: "muted", textContent: "logs/check.log" })),
    body);
}

async function showBackup(name, i) {
  try {
    const path = await invoke("show_backup", { name });
    view.note = { ok: true, text: `Aberto na pasta: ${path}` };
  } catch (error) {
    view.note = { ok: false, text: `Não consegui mostrar o backup: ${message(error)}` };
  }
  draw(`mostrar-${i}`);
}

async function openFolder() {
  try {
    const path = await invoke("open_backups");
    view.note = { ok: true, text: `Pasta aberta: ${path}` };
  } catch (error) {
    view.note = { ok: false, text: `Não consegui abrir a pasta: ${message(error)}` };
  }
  draw("btn-abrir-pasta");
}
