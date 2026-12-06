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

test("installed with the app, the update points to the app's installer and runs nothing", () => {
  const dialog = updateDialog(view({ installer: true }));
  assert.equal(dialog.title, "Atualizar agsync de 0.19.1 para 0.20.0?");
  assert.equal(dialog.run, false);
  assert.equal(dialog.command, "https://github.com/Chamoouske/agsync/releases/latest");
  assert.match(dialog.text, /instalador/);
  assert.doesNotMatch(dialog.text, /agsync update/);
});

test("installed by Scoop next to the app, Scoop still updates it", () => {
  assert.equal(updateDialog(view({ scoop: true, installer: true })).command, "scoop update agsync");
});

test("without a newer version there is nothing to update", () => {
  assert.equal(updateDialog(view({ newer: null })), null);
});

test("the tray asks the update with a step in the hash", () => {
  assert.equal(updateAsked("#bandeja/atualizar"), true);
  assert.equal(updateAsked("#bandeja"), false);
  assert.equal(updateAsked(""), false);
});

test("the icon ids match the TrayView icons of the app", () => {
  assert.deepEqual(icons("x").map((i) => i.id), ["up_to_date", "pending", "update", "problem"]);
  assert.deepEqual(icons("x").filter((i) => i.current), []);
});

test("each icon can be the current one", () => {
  for (const id of ["up_to_date", "pending", "update", "problem"]) {
    assert.deepEqual(icons(id).filter((i) => i.current).map((i) => i.id), [id]);
  }
});

test("an empty newer version offers no update", () => {
  assert.equal(updateDialog(view({ newer: "" })), null);
  assert.equal(updateDialog(view({ newer: undefined })), null);
});

test("scoop without a newer version still offers nothing", () => {
  assert.equal(updateDialog(view({ newer: null, scoop: true })), null);
});

test("the scoop dialog title names both versions", () => {
  assert.equal(updateDialog(view({ scoop: true })).title, "Atualizar agsync de 0.19.1 para 0.20.0?");
});

test("updateAsked accepts the hash with or without #, and nothing else", () => {
  assert.equal(updateAsked("bandeja/atualizar"), true);
  assert.equal(updateAsked("#bandeja/atualizar/"), false);
  assert.equal(updateAsked("#painel"), false);
});
