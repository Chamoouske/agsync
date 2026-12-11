import assert from "node:assert/strict";
import { after, test } from "node:test";
import { installDom } from "./dom-de-teste.js";

let data = null;
let checks = 0;
const fire = installDom(async (command) => {
  if (command === "panel") {
    return structuredClone(data);
  }
  if (command === "check_now") {
    checks += 1;
    return { outcome: "done", text: "sem novidade em 8d41e07" };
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
