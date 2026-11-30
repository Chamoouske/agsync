import assert from "node:assert/strict";
import { test } from "node:test";
import { addProfiles, formErrors, hookSummary, lastStep, normalizeProfile, probeSummary, scheduleSummary, schedulerNote, STEPS, wantedRef } from "./assistente.js";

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

test("step 3 says what registers the check on this OS", () => {
  assert.match(schedulerNote("Mozilla/5.0 (Windows NT 10.0; Win64; x64)"), /Agendador de Tarefas, sem admin/);
  assert.match(schedulerNote("Mozilla/5.0 (X11; Linux x86_64)"), /systemd/);
});

test("a registered check says its interval; a failure is a warning with the terminal command", () => {
  const ok = scheduleSummary({ status: "scheduled", exe: "agsync", minutes: 15, notes: ["nota"] });
  assert.deepEqual(ok, { ok: true, title: "Check agendado a cada 15 min.", detail: "nota" });
  const bad = scheduleSummary({ status: "failed", reason: "schtasks: acesso negado" });
  assert.equal(bad.ok, false);
  assert.match(bad.title, /Rode agsync init no terminal/);
  assert.equal(bad.detail, "schtasks: acesso negado");
});

test("each shell of the hook answer is one line, and a failure does not hide the others", () => {
  const lines = hookSummary([
    { outcome: "installed", shell: "bash", profile: "~/.bashrc" },
    { outcome: "already_there", shell: "zsh", profile: "~/.zshrc" },
    { outcome: "failed", shell: "fish", reason: "acesso negado" },
    { outcome: "no_profile", shell: "pwsh" },
  ]);
  assert.deepEqual(lines.map((l) => l.ok), [true, true, false, false]);
  assert.equal(lines[0].text, "bash: hook instalado em ~/.bashrc");
  assert.equal(lines[2].text, "fish: hook não instalado: acesso negado");
});

test("the last step reviews the first apply only when the repo was read", () => {
  assert.equal(lastStep("valid").review, true);
  const unread = lastStep(null);
  assert.equal(unread.review, false);
  assert.match(unread.text, /o repo não foi lido/);
  const invalid = lastStep("invalid");
  assert.equal(invalid.review, false);
  assert.match(invalid.text, /agsync.yaml não valida/);
});
