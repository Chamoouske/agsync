import assert from "node:assert/strict";
import { test } from "node:test";
import { installFakeDom, settle } from "./fake-dom.js";

const answers = {};
const doc = installFakeDom({
  search: "?timeout=2000",
  commands: {
    secrets: () => ({ file: "/home/eu/.config/agsync/secrets.env", rows: [], references_read: true }),
    secret_set: (args) => answers.secret_set(args),
    health: () => answers.health(),
  },
});
const { mountHealth, leaveHealth } = await import("./saude.js");
const main = doc.createElement("main");
main.id = "main";
main.tabIndex = -1;
doc.body.append(main);
main.append(mountHealth());
leaveHealth();
await settle();

const $ = (id) => main.querySelector(`#${id}`);
const describedBy = (id) => ($(id).getAttribute("aria-describedby") ?? "").split(" ").filter(Boolean);
const doctor = { report: { checks: [], error: null }, schedule_checked: true, ran_at: "2026-12-11T12:00:00Z" };

function press(node) {
  node.focus();
  node.click();
}

const saveButton = () => main.querySelectorAll("button").find((b) => b.textContent === "Gravar segredo");
const runButton = () => $("rodar");

test("both fields of the secret are described by the help of the form", () => {
  const help = $("segredo-ajuda");
  assert.match(help.textContent, /secrets\.env/);
  assert.deepEqual(describedBy("segredo-nome"), ["segredo-ajuda"]);
  assert.deepEqual(describedBy("segredo-valor"), ["segredo-ajuda"]);
});

test("a field with an error keeps its help and adds the error", () => {
  $("segredo-nome").value = "1 ruim";
  press(saveButton());
  assert.deepEqual(describedBy("segredo-nome"), ["segredo-ajuda", "segredo-nome-erro"]);
  assert.deepEqual(describedBy("segredo-valor"), ["segredo-ajuda", "segredo-valor-erro"]);
  $("segredo-nome").value = "TOKEN";
  $("segredo-valor").value = "x";
  answers.secret_set = () => Promise.reject(new Error("fim"));
  press(saveButton());
  assert.deepEqual(describedBy("segredo-nome"), ["segredo-ajuda"]);
});

test("while a secret is written, the keyboard is on the form title", async () => {
  await settle();
  let fail;
  answers.secret_set = () => new Promise((_, reject) => { fail = reject; });
  $("segredo-nome").value = "TOKEN";
  $("segredo-valor").value = "valor";
  press(saveButton());
  assert.equal(saveButton().disabled, true);
  assert.equal(doc.activeElement.id, "titulo-segredo");
  fail(new Error("fim"));
  await settle();
});

test("a secret that fails to be written puts the keyboard on its error", async () => {
  answers.secret_set = () => Promise.reject(new Error("secrets.env: acesso negado"));
  $("segredo-nome").value = "TOKEN";
  $("segredo-valor").value = "valor";
  press(saveButton());
  await settle();
  assert.equal(doc.activeElement.id, "erro-segredo");
  assert.match(doc.activeElement.textContent, /acesso negado/);
});

test("while the doctor runs, the keyboard is on the screen, not lost on the body", async () => {
  let fail;
  answers.health = () => new Promise((_, reject) => { fail = reject; });
  press(runButton());
  assert.equal(runButton().disabled, true);
  assert.equal(doc.activeElement.id, "main");
  fail(new Error("doctor: sem rede"));
  await settle();
  assert.equal(doc.activeElement.id, "erro-diagnostico");
  assert.match(doc.activeElement.textContent, /sem rede/);
});

test("a doctor that answers gives the keyboard back to its button", async () => {
  answers.health = () => doctor;
  press(runButton());
  await settle();
  assert.equal(doc.activeElement.id, "rodar");
});
