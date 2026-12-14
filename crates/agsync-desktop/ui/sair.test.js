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
  assert.equal(document.body.querySelectorAll(".dlg").length, 0, "the closed dialog leaves the page");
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

test("after waiting, a later Sair asks again", async () => {
  askQuit();
  buttonNamed(shown()[0], "Esperar").click();
  await settle();
  askQuit();
  assert.equal(shown().length, 1);
  buttonNamed(shown()[0], "Esperar").click();
});

test("the app is told to quit only when Sair is clicked, not when the dialog opens", async () => {
  calls.length = 0;
  askQuit();
  assert.deepEqual(calls, []);
  buttonNamed(shown()[0], "Sair").click();
  await settle();
  assert.deepEqual(calls, ["quit_confirmed"]);
});

test("the dialog is modal, labelled and offers Sair and Esperar", () => {
  askQuit();
  const [dialog] = shown();
  assert.equal(dialog.getAttribute("aria-labelledby"), "sair-title");
  assert.equal(dialog.querySelector("#sair-title").textContent, "Sair do agsync?");
  assert.deepEqual(dialog.querySelectorAll("button").map((b) => b.textContent), ["Sair", "Esperar"]);
  buttonNamed(dialog, "Esperar").click();
});
