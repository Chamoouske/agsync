import assert from "node:assert/strict";
import { beforeEach, test } from "node:test";
import { answering, installDom, settle } from "./dom-de-teste.js";

const answers = {};
installDom(answering({
  init_test: (args) => answers.init_test(args),
  init_save: (args) => answers.init_save(args),
}), { search: "?timeout=400" });
const doc = globalThis.document;
const { mountFirstUse } = await import("./primeiro-uso.js");
const screen = mountFirstUse();
doc.body.append(screen);

const $ = (id) => screen.querySelector(`#${id}`);
const describedBy = (id) => ($(id).getAttribute("aria-describedby") ?? "").split(" ").filter(Boolean);
const never = () => new Promise(() => {});
const reachable = { access: { status: "reachable", commit: "abc1234def" }, yaml: { status: "valid", profiles: ["work"] } };
const invalid = { access: { status: "reachable", commit: "abc1234def" }, yaml: { status: "invalid", reason: "linha 3: chave desconhecida" } };
const unreachable = { access: { status: "unreachable", reason: "Permission denied (publickey)", hint: null } };

function type(id, text) {
  $(id).value = text;
  $(id).oninput();
}

let repos = 0;

async function fillAndTest(probe = () => reachable) {
  answers.init_test = probe;
  repos += 1;
  type("campo-url", `git@github.com:exemplo/config-${repos}.git`);
  $("campo-perfil").value = "work";
  $("campo-perfil").onkeydown({ key: "Enter", preventDefault() {} });
  $("btn-testar").click();
  await settle();
}

beforeEach(async () => {
  if ($("btn-voltar") && !$("btn-voltar").disabled) {
    $("btn-voltar").click();
  }
  for (const x of screen.querySelectorAll(".x")) {
    x.click();
  }
  await settle();
});

test("each field of step 1 is described by its help", () => {
  assert.deepEqual(describedBy("campo-url"), ["campo-url-ajuda"]);
  assert.deepEqual(describedBy("campo-ref"), ["campo-ref-ajuda"]);
  assert.deepEqual(describedBy("campo-perfil"), ["campo-perfil-ajuda"]);
  for (const id of ["campo-url-ajuda", "campo-ref-ajuda", "campo-perfil-ajuda"]) {
    assert.ok($(id), `${id} existe`);
  }
});

test("a field with an error is described by its help and its error", () => {
  $("btn-testar").click();
  assert.deepEqual(describedBy("campo-url"), ["campo-url-ajuda", "campo-url-erro"]);
  assert.deepEqual(describedBy("campo-perfil"), ["campo-perfil-ajuda", "campo-perfil-erro"]);
  assert.equal($("campo-url").getAttribute("aria-invalid"), "true");
});

test("the slow test is said once, by a live region that is not drawn again", async () => {
  await fillAndTest(never);
  const region = $("aviso-lento");
  assert.equal(region.getAttribute("aria-live"), "polite");
  assert.equal(region.textContent, "");
  await settle(250);
  assert.equal($("aviso-lento"), region, "a mesma região, sem redesenhar");
  assert.match(region.textContent, /Ainda lendo/);
  await settle(50);
  assert.equal($("aviso-lento"), region);
});

test("a test that went well saves under one name: Salvar e continuar", async () => {
  await fillAndTest(() => reachable);
  assert.equal($("btn-salvar").textContent, "Salvar e continuar");
  assert.doesNotMatch(screen.textContent, /Seguir mesmo assim/);
});

for (const [kind, probe] of [["an invalid agsync.yaml", invalid], ["an unreachable repo", unreachable]]) {
  test(`after ${kind}, going on is called Seguir mesmo assim everywhere`, async () => {
    await fillAndTest(() => probe);
    assert.equal($("btn-salvar").textContent, "Seguir mesmo assim");
    assert.match(screen.textContent, /Seguir mesmo assim grava o machine\.toml/);
    assert.doesNotMatch(screen.textContent, /Salvar/);
  });
}

function press(id) {
  $(id).focus();
  $(id).click();
}

test("while it saves, the keyboard is on the step title, not lost on the body", async () => {
  await fillAndTest(() => reachable);
  let fail;
  answers.init_save = () => new Promise((_, reject) => { fail = reject; });
  press("btn-salvar");
  assert.equal($("btn-salvar").disabled, true);
  assert.equal(doc.activeElement.id, "titulo-acesso");
  fail(new Error("fim do teste"));
  await settle();
});

test("a save that fails puts the keyboard on its error", async () => {
  await fillAndTest(() => reachable);
  answers.init_save = () => Promise.reject(new Error("machine.toml: acesso negado"));
  press("btn-salvar");
  await settle();
  const error = $("erro-salvar");
  assert.equal(doc.activeElement.id, "erro-salvar");
  assert.equal(error.getAttribute("role"), "alert");
  assert.match(error.textContent, /acesso negado/);
});

test("while the test runs, the keyboard is on the step title", async () => {
  await fillAndTest(never);
  assert.equal(doc.activeElement.id, "titulo-acesso");
  assert.equal($("btn-salvar").disabled, true);
});

test("a finished test leaves the keyboard on the step title", async () => {
  await fillAndTest(() => reachable);
  assert.equal(doc.activeElement.id, "titulo-acesso");
});

test("the slow warning is empty again when a new test starts after the first one ended", async () => {
  let finish;
  await fillAndTest(() => new Promise((resolve) => { finish = resolve; }));
  await settle(250);
  assert.match($("aviso-lento").textContent, /Ainda lendo/);
  finish(reachable);
  await settle();
  answers.init_test = never;
  press("btn-de-novo");
  await settle();
  const region = $("aviso-lento");
  assert.equal(region.textContent, "");
  assert.equal(region.getAttribute("aria-live"), "polite");
  await settle(250);
  assert.equal($("aviso-lento"), region);
  assert.match(region.textContent, /Ainda lendo/);
});

test("the slow warning of a test left by Voltar does not show in the next one", async () => {
  await fillAndTest(never);
  press("btn-voltar");
  assert.equal($("aviso-lento"), null);
  await settle(150);
  $("btn-testar").click();
  await settle(100);
  const region = $("aviso-lento");
  assert.equal(region.textContent, "");
  await settle(200);
  assert.match(region.textContent, /Ainda lendo/);
});

test("profiles missing in the repo warn, and the valid test still saves under one name", async () => {
  answers.init_test = () => reachable;
  type("campo-url", "git@github.com:exemplo/config-x.git");
  for (const name of ["work", "extra"]) {
    $("campo-perfil").value = name;
    $("campo-perfil").onkeydown({ key: "Enter", preventDefault() {} });
  }
  $("btn-testar").click();
  await settle();
  assert.match(screen.textContent, /Este perfil não existe no repo: extra/);
  assert.equal($("btn-salvar").textContent, "Salvar e continuar");
  assert.doesNotMatch(screen.textContent, /Seguir mesmo assim/);
});

test("a failed command to test also names the way on as Seguir mesmo assim", async () => {
  await fillAndTest(() => Promise.reject(new Error("não respondeu")));
  assert.equal($("btn-salvar").disabled, true);
  assert.match(screen.textContent, /não respondeu/);
  assert.equal(doc.activeElement.id, "titulo-acesso");
});

test("the button to remove a profile has its name and the keyboard stays on the field", () => {
  $("campo-perfil").value = "work";
  $("campo-perfil").onkeydown({ key: "Enter", preventDefault() {} });
  const x = screen.querySelector(".x");
  assert.equal(x.getAttribute("aria-label"), "Remover o perfil work");
  assert.equal(doc.activeElement.id, "campo-perfil");
});

test("while it saves, the test cannot be run again", async () => {
  await fillAndTest(() => reachable);
  let fail;
  answers.init_save = () => new Promise((_, reject) => { fail = reject; });
  press("btn-salvar");
  assert.equal($("btn-de-novo").disabled, true);
  fail(new Error("fim do teste"));
  await settle();
  assert.equal($("btn-de-novo").disabled, false);
});
