import assert from "node:assert/strict";
import { test } from "node:test";
import { icons, updateAsked, updateDialog, updateProgress } from "./bandeja-estado.js";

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
  assert.equal(dialog.invoke, "update_cli");
});

test("an app that updates itself downloads, installs and reopens it with the CLI", () => {
  const dialog = updateDialog(view({ installer: true, app_update: true }));
  assert.equal(dialog.title, "Atualizar agsync de 0.19.1 para 0.20.0?");
  assert.equal(dialog.run, true);
  assert.equal(dialog.invoke, "update_app");
  assert.equal(dialog.command, null);
  assert.match(dialog.text, /reabre/);
  assert.match(dialog.text, /CLI/);
  assert.match(dialog.text, /assinatura/);
});

test("installed by Scoop, Scoop still updates it even where the app updates itself", () => {
  assert.equal(updateDialog(view({ scoop: true, app_update: true })).command, "scoop update agsync");
});

test("installed by Scoop, the update only shows the command to run", () => {
  const dialog = updateDialog(view({ scoop: true }));
  assert.equal(dialog.run, false);
  assert.equal(dialog.command, "scoop update agsync");
  assert.match(dialog.text, /Scoop/);
});

test("installed by Scoop, the dialog says to quit the app before and to open it again after", () => {
  const text = updateDialog(view({ scoop: true })).text;
  assert.match(text, /Sair/);
  assert.match(text, /menu Iniciar/);
});

test("installed with the app by the deb, the update points to the release and apt and runs nothing", () => {
  const dialog = updateDialog(view({ installer: true, app_update: false }));
  assert.equal(dialog.title, "Atualizar agsync de 0.19.1 para 0.20.0?");
  assert.equal(dialog.run, false);
  assert.equal(dialog.command, "https://github.com/Chamoouske/agsync/releases");
  assert.match(dialog.text, /\.deb/);
  assert.match(dialog.text, /sudo apt install \.\/agsync-desktop-amd64\.deb/);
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

test("the app's update says how much was downloaded, then that it reopens", () => {
  assert.equal(updateProgress({ kind: "downloading", downloaded: 2_100_000, total: 8_400_000 }), "Baixando o app novo: 2,1 de 8,4 MB (25%)");
  assert.equal(updateProgress({ kind: "downloading", downloaded: 3_000_000, total: null }), "Baixando o app novo: 3,0 MB");
  assert.equal(updateProgress({ kind: "installing" }), "Instalando: o app fecha e reabre na versão nova");
});

test("the CLI on its own runs update_cli and shows agsync update", () => {
  const dialog = updateDialog(view({ installer: false, app_update: false }));
  assert.equal(dialog.invoke, "update_cli");
  assert.equal(dialog.command, "agsync update");
});

test("only the app's own update runs update_app", () => {
  for (const over of [{ installer: true }, { installer: false }, { scoop: true }]) {
    assert.notEqual(updateDialog(view({ ...over, app_update: false }))?.invoke, "update_app");
  }
  assert.equal(updateDialog(view({ app_update: true, newer: null })), null);
});

test("the deb dialog runs nothing and has no command to invoke", () => {
  const dialog = updateDialog(view({ installer: true, app_update: false }));
  assert.equal(dialog.run, false);
  assert.equal(dialog.invoke, undefined);
});

test("updateProgress shows 0% at the start, 100% at the end and floors the percentage", () => {
  assert.equal(updateProgress({ kind: "downloading", downloaded: 0, total: 8_400_000 }), "Baixando o app novo: 0,0 de 8,4 MB (0%)");
  assert.equal(updateProgress({ kind: "downloading", downloaded: 8_400_000, total: 8_400_000 }), "Baixando o app novo: 8,4 de 8,4 MB (100%)");
  assert.equal(updateProgress({ kind: "downloading", downloaded: 2_999_999, total: 3_000_000 }), "Baixando o app novo: 3,0 de 3,0 MB (99%)");
  assert.equal(updateProgress({ kind: "downloading", downloaded: 1_000_000, total: 0 }), "Baixando o app novo: 1,0 MB");
});

test("the download never reads over 100% when the server miscounts", () => {
  assert.equal(updateProgress({ kind: "downloading", downloaded: 9_000_000, total: 8_400_000 }), "Baixando o app novo: 9,0 de 8,4 MB (100%)");
});

test("the app's update warns that the MSI asks for administrator rights", () => {
  assert.match(updateDialog(view({ installer: true, app_update: true })).text, /MSI.*administrador/);
});

test("installed by Scoop, the dialog never runs anything and wins over the app updater", () => {
  const dialog = updateDialog(view({ scoop: true, app_update: true, installer: true }));
  assert.equal(dialog.run, false);
  assert.equal(dialog.command, "scoop update agsync");
  assert.equal(dialog.invoke, undefined);
  assert.equal(dialog.title, "Atualizar agsync de 0.19.1 para 0.20.0?");
});

test("installed by Scoop with nothing newer, there is no dialog", () => {
  assert.equal(updateDialog(view({ scoop: true, newer: null })), null);
});
