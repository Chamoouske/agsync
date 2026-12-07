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

test("update_cli succeeds and the tray then has no newer version", async () => {
  const message = await mock("update_cli");
  assert.match(message, /0\.20\.0/);
  const view = await mock("tray");
  assert.equal(view.newer, null);
  assert.equal(view.current, "0.20.0");
  assert.equal(view.items.some((i) => i.id === "update"), false);
});
