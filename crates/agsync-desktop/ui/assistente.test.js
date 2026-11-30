import assert from "node:assert/strict";
import { test } from "node:test";
import { addProfiles, formErrors, normalizeProfile, probeSummary, STEPS, wantedRef } from "./assistente.js";

const COMMIT = "8d41e07a1b2c3d4e5f60718293a4b5c6d7e8f901";
const reachable = (yaml) => ({ access: { status: "reachable", commit: COMMIT }, yaml });

test("the assistant has the five steps of agsync init, in order", () => {
  assert.deepEqual(STEPS, ["Repositório", "Acesso ao repo", "Agendamento", "Hook de shell", "Primeiro apply"]);
});

test("a profile name has no blanks nor commas", () => {
  assert.equal(normalizeProfile("  work "), "work");
  assert.equal(normalizeProfile(""), null);
  assert.equal(normalizeProfile("a b"), null);
  assert.equal(normalizeProfile("a,b"), null);
});

test("typing several profiles adds each once, in order", () => {
  assert.deepEqual(addProfiles([], "work, home  work"), ["work", "home"]);
  assert.deepEqual(addProfiles(["work"], "home work"), ["work", "home"]);
  assert.deepEqual(addProfiles(["work"], "  ,  "), ["work"]);
});

test("the form needs a url and a profile, and a ref without blanks", () => {
  assert.deepEqual(formErrors({ url: "", ref: "", profiles: [] }), { url: "Informe a URL do repo.", profiles: "Escolha ao menos um perfil." });
  assert.deepEqual(formErrors({ url: "  ", ref: "", profiles: ["work"] }), { url: "Informe a URL do repo." });
  assert.deepEqual(formErrors({ url: "u", ref: "a b", profiles: ["work"] }), { ref: "A ref não pode ter espaços." });
  assert.deepEqual(formErrors({ url: "u", ref: "", profiles: ["work"] }), {});
});

test("an empty ref is the default one; anything else is sent trimmed", () => {
  assert.equal(wantedRef(""), null);
  assert.equal(wantedRef("  "), null);
  assert.equal(wantedRef(" v1 "), "v1");
});

test("a repo that answers with a valid yaml shows the commit and its profiles", () => {
  const sum = probeSummary(reachable({ status: "valid", profiles: ["work", "home"], silent_update: false }), ["work"]);
  assert.deepEqual(sum, { reachable: true, commit: "8d41e07", hint: null, reason: null, yaml: "valid", yamlError: null, repoProfiles: ["work", "home"], unknown: [] });
});

test("a chosen profile the repo does not declare is flagged, unless the repo declares none", () => {
  const declared = reachable({ status: "valid", profiles: ["work"], silent_update: false });
  assert.deepEqual(probeSummary(declared, ["work", "casa"]).unknown, ["casa"]);
  const none = reachable({ status: "valid", profiles: [], silent_update: false });
  assert.deepEqual(probeSummary(none, ["casa"]).unknown, []);
});

test("an agsync.yaml that does not validate is the repo answering, with its error", () => {
  const sum = probeSummary(reachable({ status: "invalid", reason: "agsync.yaml linha 4: x" }), ["work"]);
  assert.equal(sum.reachable, true);
  assert.equal(sum.yaml, "invalid");
  assert.equal(sum.yamlError, "agsync.yaml linha 4: x");
});

test("an unreachable repo gives the git output and the hint, and no yaml", () => {
  const sum = probeSummary({ access: { status: "unreachable", reason: "Permission denied (publickey).", hint: "ssh-add" }, yaml: null }, ["work"]);
  assert.equal(sum.reachable, false);
  assert.equal(sum.reason, "Permission denied (publickey).");
  assert.equal(sum.hint, "ssh-add");
  assert.equal(sum.yaml, null);
  assert.equal(sum.commit, null);
});
