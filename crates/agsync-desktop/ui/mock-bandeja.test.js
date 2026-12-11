import assert from "node:assert/strict";
import { test } from "node:test";
import { mock } from "./mock.js";

test("the default tray scenario has pending changes and a newer agsync", async () => {
  const view = await mock("tray");
  assert.equal(view.configured, true);
  assert.equal(view.icon, "pending");
  assert.equal(view.newer, "0.20.0");
  assert.equal(view.current, "0.19.1");
  assert.equal(view.scoop, false);
  assert.equal(view.installer, false);
  assert.deepEqual(view.items.map((i) => i.id), ["review", "panel", "update", "quit"]);
  assert.equal(view.items.at(-1).label, "Sair");
  assert.match(view.repo, / · /);
});

test("the update item names the newer version", async () => {
  const view = await mock("tray");
  assert.equal(view.items.find((i) => i.id === "update").label, `Atualizar agsync para ${view.newer}…`);
});

test("start with the system is off until turned on, and turns off again", async () => {
  assert.equal(await mock("autostart"), false);
  assert.equal(await mock("autostart_set", { enabled: true }), true);
  assert.equal(await mock("autostart"), true);
  assert.equal(await mock("autostart_set", { enabled: false }), false);
  assert.equal(await mock("autostart"), false);
});

test("update_cli succeeds and the tray then has no newer version", async () => {
  const message = await mock("update_cli");
  assert.match(message, /0\.20\.0/);
  const view = await mock("tray");
  assert.equal(view.newer, null);
  assert.equal(view.current, "0.20.0");
  assert.equal(view.items.some((i) => i.id === "update"), false);
});

test("turning start with the system on or off twice leaves it in the last state", async () => {
  assert.equal(await mock("autostart_set", { enabled: true }), true);
  assert.equal(await mock("autostart_set", { enabled: true }), true);
  assert.equal(await mock("autostart"), true);
  assert.equal(await mock("autostart_set", { enabled: false }), false);
  assert.equal(await mock("autostart_set", { enabled: false }), false);
  assert.equal(await mock("autostart"), false);
});

test("autostart_set answers how it ended up, as a boolean", async () => {
  assert.equal(await mock("autostart_set", { enabled: 1 }), true);
  assert.equal(await mock("autostart_set", { enabled: 0 }), false);
  assert.equal(await mock("autostart_set", { enabled: undefined }), false);
  assert.equal(await mock("autostart_set", { enabled: false }), false);
});

test("update_app reports the download and the install, then the tray has no newer version", async () => {
  const steps = [];
  const version = await mock("update_app", {}, (step) => steps.push(step));
  assert.equal(version, "0.20.0");
  assert.equal(steps[0].kind, "downloading");
  assert.ok(steps.some((s) => s.kind === "downloading" && s.downloaded === s.total));
  assert.equal(steps.at(-1).kind, "installing");
  assert.equal((await mock("tray")).newer, null);
});

test("the default tray scenario is a CLI on its own: it does not update the app", async () => {
  const view = await mock("tray");
  assert.equal(view.app_update, false);
});
