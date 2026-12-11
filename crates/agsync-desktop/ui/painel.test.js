import assert from "node:assert/strict";
import { after, mock, test } from "node:test";
import { installDom } from "./dom-de-teste.js";

let data = null;
let checks = 0;
let checkAnswer = { outcome: "done", text: "sem novidade em 8d41e07" };
const fire = installDom(async (command) => {
  if (command === "panel") {
    return structuredClone(data);
  }
  if (command === "check_now") {
    checks += 1;
    return checkAnswer;
  }
  throw new Error(`comando inesperado: ${command}`);
});
const { leavePanel, mountPanel } = await import("./painel.js");

after(leavePanel);

/** A configured machine, as the `panel` command says it. */
function machine(repo = {}) {
  return {
    configured: true,
    repo: { repo: "r", git_ref: "main", profiles: [], applied: "3f2a9c1", applied_at: null, remote: "8d41e07", checked_at: "2026-11-30T11:50:00Z", check_interval_minutes: 15, ...repo },
    agents: [],
    items: [],
    pending: null,
    changes: 0,
    manual: 0,
  };
}

/** Lets the reads and the check that are under way finish. */
async function settle() {
  for (let i = 0; i < 20; i += 1) {
    await new Promise((resolve) => setImmediate(resolve));
  }
}

function times(text, part) {
  return text.split(part).length - 1;
}

async function show(panel) {
  data = panel;
  const root = mountPanel(true);
  await settle();
  return root;
}

test("a machine no check has read says so once, and says 'Última verificação: nunca' once", async () => {
  const root = await show(machine({ remote: null, checked_at: null }));
  const text = root.textContent;
  assert.equal(times(text, "Nenhum check leu o repo ainda"), 1);
  assert.equal(times(text, "Última verificação: nunca"), 1);
  assert.equal(times(text, "Última verificação"), 1);
  assert.equal(times(text, "nunca verificado"), 0);
  assert.equal(times(text, "nenhum check viu o repo ainda"), 0);
});

test("the remote commit seen by a check that left no line is not 'visto no último check' beside 'nunca'", async () => {
  const root = await show(machine({ checked_at: null }));
  const text = root.textContent;
  assert.equal(times(text, "visto no último check"), 0);
  assert.equal(times(text, "Última verificação: nunca"), 1);
  assert.equal(times(text, "nunca verificado"), 0);
});

test("a checked machine shows the last check once", async () => {
  const root = await show(machine());
  const text = root.textContent;
  assert.equal(times(text, "Última verificação"), 1);
  assert.equal(times(text, "visto no último check"), 0);
});

test("'Verificação concluída.' shows once after Verificar agora", async () => {
  const root = await show(machine());
  const before = checks;
  root.querySelector("#btn-verificar").onclick();
  await settle();
  assert.equal(checks, before + 1);
  assert.equal(times(root.textContent, "Verificação concluída."), 1);
});

test("'Verificação concluída.' goes away on the reload by focus and does not come back", async () => {
  const root = await show(machine());
  root.querySelector("#btn-verificar").onclick();
  await settle();
  assert.equal(times(root.textContent, "Verificação concluída."), 1);
  fire("focus");
  await settle();
  assert.equal(times(root.textContent, "Verificação concluída."), 0);
  fire("focus");
  await settle();
  assert.equal(times(root.textContent, "Verificação concluída."), 0);
});

test("'Verificação concluída.' goes away on the next read when the data changed too", async () => {
  const root = await show(machine());
  root.querySelector("#btn-verificar").onclick();
  await settle();
  data = machine({ checked_at: "2026-11-30T11:55:00Z" });
  fire("focus");
  await settle();
  assert.equal(times(root.textContent, "Verificação concluída."), 0);
});

async function checked(panel) {
  checkAnswer = { outcome: "done", text: "sem novidade em 8d41e07" };
  const root = await show(panel);
  root.querySelector("#btn-verificar").onclick();
  await settle();
  assert.equal(times(root.textContent, "Verificação concluída."), 1);
  return root;
}

test("'Verificação concluída.' goes away on the 60 s timer and does not come back", async () => {
  leavePanel();
  mock.timers.enable({ apis: ["setInterval"] });
  try {
    const root = await checked(machine());
    mock.timers.tick(60_000);
    await settle();
    assert.equal(times(root.textContent, "Verificação concluída."), 0);
    mock.timers.tick(60_000);
    await settle();
    assert.equal(times(root.textContent, "Verificação concluída."), 0);
  } finally {
    leavePanel();
    mock.timers.reset();
  }
  mountPanel(false);
});

test("'Verificação concluída.' goes away when the window becomes visible again", async () => {
  const root = await checked(machine());
  document.visibilityState = "visible";
  fire.document("visibilitychange");
  await settle();
  assert.equal(times(root.textContent, "Verificação concluída."), 0);
  fire.document("visibilitychange");
  await settle();
  assert.equal(times(root.textContent, "Verificação concluída."), 0);
});

test("a hidden window does not reload, so the note stays until it is visible", async () => {
  const root = await checked(machine());
  document.visibilityState = "hidden";
  fire("focus");
  fire.document("visibilitychange");
  await settle();
  assert.equal(times(root.textContent, "Verificação concluída."), 1);
  document.visibilityState = "visible";
  fire.document("visibilitychange");
  await settle();
  assert.equal(times(root.textContent, "Verificação concluída."), 0);
});

test("'Verificação concluída.' goes away on Recarregar and does not come back", async () => {
  const root = await checked(machine());
  root.querySelector("#btn-recarregar").onclick();
  await settle();
  assert.equal(times(root.textContent, "Verificação concluída."), 0);
  root.querySelector("#btn-recarregar").onclick();
  await settle();
  assert.equal(times(root.textContent, "Verificação concluída."), 0);
});

test("a new check shows the note again, once", async () => {
  const root = await checked(machine());
  fire("focus");
  await settle();
  root.querySelector("#btn-verificar").onclick();
  await settle();
  assert.equal(times(root.textContent, "Verificação concluída."), 1);
});

test("a busy check says nothing was done once, and that note goes away on the reload", async () => {
  checkAnswer = { outcome: "busy" };
  const root = await show(machine());
  root.querySelector("#btn-verificar").onclick();
  await settle();
  assert.equal(times(root.textContent, "nada foi feito"), 1);
  assert.equal(times(root.textContent, "Verificação concluída."), 0);
  fire("focus");
  await settle();
  assert.equal(times(root.textContent, "nada foi feito"), 0);
  checkAnswer = { outcome: "done", text: "sem novidade em 8d41e07" };
});

test("an unreachable remote shows the problem and no 'Verificação concluída.'", async () => {
  checkAnswer = { outcome: "done", text: "remoto inacessivel, nada mudou: x" };
  const root = await show(machine());
  root.querySelector("#btn-verificar").onclick();
  await settle();
  assert.equal(times(root.textContent, "Verificação concluída."), 0);
  assert.equal(times(root.textContent, "Não consegui verificar"), 1);
  assert.equal(times(root.textContent, "Última verificação"), 1);
  checkAnswer = { outcome: "done", text: "sem novidade em 8d41e07" };
  root.querySelector("#btn-verificar").onclick();
  await settle();
  assert.equal(times(root.textContent, "Não consegui verificar"), 0);
});

test("pending changes show 'Última verificação' once, and 'nunca' once when no line exists", async () => {
  const withLine = await show({ ...machine(), changes: 2, pending: { kind: "changes", builds: [] } });
  assert.equal(times(withLine.textContent, "Última verificação"), 1);
  const never = await show({ ...machine({ checked_at: null }), changes: 2, pending: { kind: "changes", builds: [] } });
  assert.equal(times(never.textContent, "Última verificação: nunca"), 1);
  assert.equal(times(never.textContent, "Última verificação"), 1);
  assert.equal(times(never.textContent, "Nenhum check leu o repo ainda"), 0);
  assert.equal(times(never.textContent, "visto no último check"), 0);
});

test("an invalid agsync.yaml shows 'Última verificação' once", async () => {
  const root = await show({ ...machine({ checked_at: null }), pending: { kind: "invalid", commit: "8d41e07aaaa", reason: "campo x" } });
  const text = root.textContent;
  assert.equal(times(text, "agsync.yaml inválido no commit"), 1);
  assert.equal(times(text, "Última verificação: nunca"), 1);
  assert.equal(times(text, "Última verificação"), 1);
  assert.equal(times(text, "Nenhum check leu o repo ainda"), 0);
});

test("an up-to-date machine shows 'Em dia' once and no 'nunca'", async () => {
  const root = await show(machine());
  const text = root.textContent;
  assert.equal(times(text, "Em dia. Nada a revisar."), 1);
  assert.equal(times(text, "nunca"), 0);
});

test("the three unchecked messages never repeat across reloads", async () => {
  const root = await show(machine({ remote: null, checked_at: null }));
  fire("focus");
  await settle();
  root.querySelector("#btn-recarregar").onclick();
  await settle();
  const text = root.textContent;
  assert.equal(times(text, "Nenhum check leu o repo ainda"), 1);
  assert.equal(times(text, "Verificação concluída."), 0);
  assert.equal(times(text, "Última verificação: nunca"), 1);
});

test("'Verificação concluída.' goes away when two reloads overlap", async () => {
  const root = await checked(machine());
  fire.document("visibilitychange");
  fire("focus");
  await settle();
  assert.equal(times(root.textContent, "Verificação concluída."), 0);
});

test("the masked repo URL keeps no userinfo, has the same title, and its *** is read as 'dados ocultos'", async () => {
  const root = await show(machine({ repo: "https://***@github.com/a/agsync-config.git" }));
  const hidden = root.querySelectorAll("[aria-label]").filter((n) => n.getAttribute("aria-label") === "dados ocultos");
  assert.equal(hidden.length, 1);
  const repo = hidden[0].parentElement;
  assert.equal(repo.textContent, "https://***@github.com/a/agsync-config.git");
  assert.equal(repo.title, "https://***@github.com/a/agsync-config.git");
  assert.doesNotMatch(root.textContent, /ghp_|token|:\/\/[^*@\s]+@/);
});
