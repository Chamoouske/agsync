import assert from "node:assert/strict";
import { test } from "node:test";
import { answering, installDom, settle } from "./dom-de-teste.js";

const answers = {};
const logged = [];
installDom(answering({
  secrets: () => ({ file: "/home/eu/.config/agsync/secrets.env", rows: [], references_read: true }),
  secret_set: (args) => answers.secret_set(args),
  health: () => answers.health(),
  reinstall_schedule: () => answers.reinstall_schedule(),
  log_ui_error: (args) => { logged.push(args); },
}), { search: "?timeout=400" });
const doc = globalThis.document;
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

const withFix = {
  report: { checks: [{ level: "problem", text: "agendamento ausente", fix: "schedule" }], error: null, complete: true },
  schedule_checked: true,
  ran_at: "2026-12-11T12:00:00Z",
};

test("a slow doctor says so without taking the keyboard from where it waits", async () => {
  let finish;
  answers.health = () => new Promise((resolve) => { finish = resolve; });
  press(runButton());
  assert.equal(doc.activeElement.id, "main");
  await settle(250);
  assert.match(main.textContent, /Ainda rodando/);
  assert.equal(doc.activeElement.id, "main");
  finish(doctor);
  await settle();
  assert.equal(doc.activeElement.id, "rodar");
});

test("reinstalling the schedule keeps the keyboard on the row while it runs and after it fails", async () => {
  answers.health = () => withFix;
  press(runButton());
  await settle();
  let finish;
  answers.reinstall_schedule = () => new Promise((resolve) => { finish = resolve; });
  press($("corrigir-0"));
  assert.equal($("corrigir-0").disabled, true);
  assert.equal(doc.activeElement.id, "linha-0");
  finish({ health: withFix, scheduling: { status: "failed", reason: "schtasks /Create: acesso negado" } });
  await settle();
  assert.equal(doc.activeElement.id, "linha-0");
});

test("a failed reinstall shows one sentence and the next step, and leaves its output to the app log", async () => {
  answers.health = () => withFix;
  press(runButton());
  await settle();
  logged.length = 0;
  answers.reinstall_schedule = async () => ({ health: withFix, scheduling: { status: "failed", reason: "gravar C:\\x\\task.xml: caminho sem pasta pai" } });
  press($("corrigir-0"));
  await settle();
  const note = main.querySelectorAll("[role]").find((n) => n.getAttribute("role") === "alert");
  assert.match(note.textContent, /O sistema não deixou registrar o agendamento\./);
  assert.match(note.textContent, /Próximo passo: rode agsync schedule install no terminal/);
  assert.ok(note.querySelectorAll("button").some((b) => b.textContent === "Abrir log"));
  assert.doesNotMatch(main.textContent, /caminho sem pasta pai/);
  assert.equal(logged.length, 0, "the core logs the failed answer");
});

test("a reinstall that breaks in the window logs what broke, since the core never saw it", async () => {
  answers.health = () => withFix;
  press(runButton());
  await settle();
  logged.length = 0;
  answers.reinstall_schedule = async () => ({ health: withFix });
  press($("corrigir-0"));
  await settle();
  assert.match(main.textContent, /O sistema não deixou registrar o agendamento\./);
  assert.equal(logged.length, 1);
  assert.equal(logged[0].source, "reinstall_schedule");
  assert.match(logged[0].message, /status/);
});

test("a reinstall that fixes the line leaves the keyboard on the line, not on the body", async () => {
  answers.health = () => withFix;
  press(runButton());
  await settle();
  answers.reinstall_schedule = async () => ({ health: doctor, scheduling: { status: "scheduled" } });
  press($("corrigir-0"));
  await settle();
  assert.notEqual(doc.activeElement.tagName, "BODY");
  assert.match(main.textContent, /Agendamento reinstalado/);
});

test("a doctor that ends while the user types a secret leaves the keyboard in the form", async () => {
  let answer;
  answers.health = () => new Promise((resolve) => { answer = resolve; });
  press(runButton());
  $("segredo-valor").focus();
  answer(doctor);
  await settle();
  assert.equal(doc.activeElement.id, "segredo-valor");
});

test("a reinstall that rejects shows the translated sentence, not the raw error, and the UI does not log it twice", async () => {
  answers.health = () => withFix;
  press(runButton());
  await settle();
  logged.length = 0;
  answers.reinstall_schedule = () => Promise.reject("schtasks /Create: acesso negado");
  press($("corrigir-0"));
  await settle();
  const note = main.querySelectorAll("[role]").find((n) => n.getAttribute("role") === "alert");
  assert.match(note.textContent, /O sistema negou permissão para registrar o agendamento\./);
  assert.match(note.textContent, /Próximo passo: rode agsync schedule install no terminal/);
  assert.ok(note.querySelectorAll("button").some((b) => b.textContent === "Abrir log"));
  assert.doesNotMatch(main.textContent, /schtasks/);
  assert.equal(logged.length, 0);
});

test("a rejection that is not an Error is also translated and kept off the screen", async () => {
  answers.health = () => withFix;
  press(runButton());
  await settle();
  answers.reinstall_schedule = () => Promise.reject("A reinstalação do agendamento não respondeu em 30 s");
  press($("corrigir-0"));
  await settle();
  assert.match(main.textContent, /A reinstalação do agendamento não respondeu a tempo\./);
  assert.match(main.textContent, /Rodar diagnóstico/);
  assert.doesNotMatch(main.textContent, /30 s/);
});

test("the first screen after running says Rodado agora, never agora há pouco", async () => {
  answers.health = () => ({ ...doctor, ran_at: new Date().toISOString().replace(/\.\d+Z$/, "Z") });
  press(runButton());
  await settle();
  assert.match(main.textContent, /Rodado agora/);
  assert.doesNotMatch(main.textContent, /há pouco/);
});

test("the summary on screen lists the unchecked schedule even with a problem or a doctor that stopped", async () => {
  answers.health = () => ({
    report: { checks: [{ level: "problem", text: "x" }], complete: true, error: null },
    schedule_checked: false,
    ran_at: "2026-12-11T12:00:00Z",
  });
  press(runButton());
  await settle();
  assert.match(main.textContent, /1 problema\. O agendamento não foi verificado aqui\./);
  answers.health = () => ({
    report: { checks: [], complete: false, error: "ler machine.toml: ilegivel" },
    schedule_checked: false,
    ran_at: "2026-12-11T12:00:00Z",
  });
  press(runButton());
  await settle();
  assert.match(main.textContent, /O diagnóstico parou antes do fim\. O agendamento não foi verificado aqui\./);
});
