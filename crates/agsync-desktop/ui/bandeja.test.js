import assert from "node:assert/strict";
import { test } from "node:test";
import { answering, installDom, settle } from "./dom-de-teste.js";

let update;
const tray = {
  configured: true, icon: "update", title: "agsync 0.20.0 disponível", repo: null,
  current: "0.19.1", newer: "0.20.0", app_update: true, scoop: false,
  items: [{ id: "update", label: "Atualizar agsync" }],
};
const fire = installDom(answering({ tray: () => tray, autostart: () => false, update_app: () => update() }));
// The fake has no compound selectors: no other dialog is open in these tests.
document.querySelector = () => null;
// `update_app` sends its steps on a channel.
window.__TAURI__.core.Channel = class {};
const { mountTray } = await import("./bandeja.js");

const buttonNamed = (node, text) => node.querySelectorAll("button").find((b) => b.textContent === text);

async function openDialog() {
  const screen = mountTray(true);
  document.body.replaceChildren(screen);
  await settle();
  buttonNamed(screen, "Atualizar agsync").click();
  return document.body.querySelector(".dlg");
}

/** True when Esc was held back, so the dialog stays open. */
function esc() {
  let prevented = false;
  fire.document("keydown", { key: "Escape", preventDefault: () => { prevented = true; } });
  return prevented;
}

test("Esc does not close the dialog while the update runs, not even twice", async () => {
  let end;
  update = () => new Promise((resolve) => { end = resolve; });
  const dialog = await openDialog();
  assert.equal(esc(), false, "before the update Esc cancels as always");
  buttonNamed(dialog, "Atualizar").click();
  assert.equal(esc(), true);
  assert.equal(esc(), true);
  end(null);
  await settle();
  assert.equal(esc(), false, "after it Esc closes again");
  dialog.close();
});

test("an update refused during an apply says it was postponed, not that it failed", async () => {
  update = () => null;
  const dialog = await openDialog();
  buttonNamed(dialog, "Atualizar").click();
  await settle();
  assert.match(dialog.textContent, /Atualização adiada/);
  assert.match(dialog.textContent, /Há um apply ou rollback em andamento\. Nada foi trocado\./);
  assert.match(dialog.textContent, /espere terminar e clique em Atualizar de novo/);
  assert.doesNotMatch(dialog.textContent, /Abrir log|baixe a versão/);
  assert.ok(dialog.querySelector(".warn"));
  assert.equal(dialog.querySelector(".bad"), null);
  assert.equal(buttonNamed(dialog, "Atualizar").disabled, false);
  assert.equal(document.activeElement, buttonNamed(dialog, "Fechar"));
  dialog.close();
});
