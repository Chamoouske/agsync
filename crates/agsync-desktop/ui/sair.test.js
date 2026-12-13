import assert from "node:assert/strict";
import { test } from "node:test";
import { answering, installDom, settle } from "./dom-de-teste.js";

const calls = [];
installDom(answering({ quit_confirmed: () => calls.push("quit_confirmed") }));
const { askQuit } = await import("./sair.js");

function shown() {
  return document.body.querySelectorAll(".dlg").filter((d) => d.open);
}

function buttonNamed(dialog, text) {
  return dialog.querySelectorAll("button").find((b) => b.textContent === text);
}

test("the dialog says an apply is running and waiting has the focus", () => {
  askQuit();
  const [dialog] = shown();
  assert.match(dialog.textContent, /Uma aplicação está em andamento/);
  assert.equal(document.activeElement, buttonNamed(dialog, "Esperar"));
  buttonNamed(dialog, "Esperar").click();
});

test("waiting closes the dialog and the app goes on", async () => {
  calls.length = 0;
  askQuit();
  buttonNamed(shown()[0], "Esperar").click();
  await settle();
  assert.equal(shown().length, 0);
  assert.deepEqual(calls, []);
});

test("confirming tells the app to quit when the apply ends", async () => {
  calls.length = 0;
  askQuit();
  buttonNamed(shown()[0], "Sair").click();
  await settle();
  assert.equal(shown().length, 0);
  assert.deepEqual(calls, ["quit_confirmed"]);
});

test("a second Sair while the dialog is open does not stack another", () => {
  askQuit();
  askQuit();
  assert.equal(shown().length, 1);
  buttonNamed(shown()[0], "Esperar").click();
});
