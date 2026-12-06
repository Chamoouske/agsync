import assert from "node:assert/strict";
import { test } from "node:test";
import { icons, updateAsked, updateDialog } from "./bandeja-estado.js";

const view = (over = {}) => ({
  configured: true,
  icon: "update",
  title: "agsync 0.20.0 disponível (atual 0.19.1)",
  repo: "github.com/acme/agent-config · main",
  items: [],
  current: "0.19.1",
  newer: "0.20.0",
  scoop: false,
  ...over,
});

test("the four icons are listed with the current one marked", () => {
  const list = icons("pending");
  assert.deepEqual(list.map((i) => i.label), ["Em dia", "Mudanças pendentes", "Versão nova do agsync", "Problema"]);
  assert.deepEqual(list.map((i) => i.kind), ["ok", "warn", "info", "bad"]);
  assert.deepEqual(list.filter((i) => i.current).map((i) => i.id), ["pending"]);
});

test("the update runs agsync update after the question", () => {
  const dialog = updateDialog(view());
  assert.equal(dialog.title, "Atualizar agsync de 0.19.1 para 0.20.0?");
  assert.equal(dialog.run, true);
  assert.equal(dialog.command, "agsync update");
});

test("installed by Scoop, the update only shows the command to run", () => {
  const dialog = updateDialog(view({ scoop: true }));
  assert.equal(dialog.run, false);
  assert.equal(dialog.command, "scoop update agsync");
  assert.match(dialog.text, /Scoop/);
});

test("without a newer version there is nothing to update", () => {
  assert.equal(updateDialog(view({ newer: null })), null);
});

test("the tray asks the update with a step in the hash", () => {
  assert.equal(updateAsked("#bandeja/atualizar"), true);
  assert.equal(updateAsked("#bandeja"), false);
  assert.equal(updateAsked(""), false);
});
