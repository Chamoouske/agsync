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

test("the default tray scenario updates the app itself, the only install where the updater finds a newer version", async () => {
  const view = await mock("tray");
  assert.equal(view.app_update, true);
});

test("the tray of the mock offers no command but update_app to update", async () => {
  await assert.rejects(mock("update_cli"));
});

test("update_app progress never goes backwards and ends in the install", async () => {
  const steps = [];
  await mock("update_app", {}, (step) => steps.push(step));
  const downloads = steps.filter((s) => s.kind === "downloading");
  assert.ok(downloads.length > 1);
  for (let i = 1; i < downloads.length; i += 1) {
    assert.ok(downloads[i].downloaded > downloads[i - 1].downloaded);
  }
  assert.equal(steps.at(-1).kind, "installing");
});

test("update_app reports the download and the install, then the tray has no newer version", async () => {
  const steps = [];
  const version = await mock("update_app", {}, (step) => steps.push(step));
  assert.equal(version, "0.20.0");
  assert.equal(steps[0].kind, "downloading");
  assert.ok(steps.some((s) => s.kind === "downloading" && s.downloaded === s.total));
  assert.equal(steps.at(-1).kind, "installing");
  const view = await mock("tray");
  assert.equal(view.newer, null);
  assert.equal(view.current, "0.20.0");
  assert.equal(view.items.some((i) => i.id === "update"), false);
});

test("the tray view of the mock has no installer field and only the fields of TrayView", async () => {
  const view = await mock("tray");
  assert.deepEqual(Object.keys(view).sort(), ["app_update", "configured", "current", "icon", "items", "newer", "repo", "scoop", "title"]);
});
