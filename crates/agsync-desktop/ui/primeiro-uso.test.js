import assert from "node:assert/strict";
import { beforeEach, test } from "node:test";
import { installFakeDom, settle } from "./fake-dom.js";

const answers = {};
const doc = installFakeDom({
  search: "?timeout=400",
  commands: {
    init_test: (args) => answers.init_test(args),
    init_save: (args) => answers.init_save(args),
  },
});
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
