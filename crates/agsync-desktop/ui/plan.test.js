import assert from "node:assert/strict";
import { test } from "node:test";
import { agentsWithChanges, canAdopt, changes, closing, conflicts, countChanges, describe, isEmpty, isPending, nothingApplied, op, plural, reviewed, shortSha, splitRows, splitSkipped, summarize } from "./plan.js";

const change = (action, name = "x") => ({ kind: "mcp", name, action, detail: null, origin: null });
const plan = (agents, builds = []) => ({ agents, builds, warnings: [], skipped: [], profiles: [], repo: "r", git_ref: "main", applied: null, remote: "8d41e07a" });

test("conflicts are not changes: apply leaves them alone", () => {
  const p = plan([{ agent: "codex", changes: [change("conflict"), change("add"), change("remove")] }]);
  assert.equal(countChanges(p), 2);
  assert.equal(conflicts(p).length, 1);
  assert.equal(conflicts(p)[0].agent, "codex");
});

test("only conflicts and no build is still Nada a mudar, and the adopt choice stays", () => {
  const p = plan([{ agent: "codex", changes: [change("conflict")] }]);
  assert.equal(isEmpty(p), true);
  assert.equal(canAdopt(p), true);
});

test("a build alone is not empty", () => {
  assert.equal(isEmpty(plan([], [{ name: "linear" }])), false);
});

test("after adopting, the adoption keeps the checkbox visible so it can be undone", () => {
  assert.equal(canAdopt(plan([{ agent: "codex", changes: [change("adopt")] }])), true);
  assert.equal(canAdopt(plan([{ agent: "codex", changes: [change("add")] }])), false);
});

test("agents without changes are left out", () => {
  const p = plan([{ agent: "claude", changes: [] }, { agent: "codex", changes: [change("add")] }]);
  assert.deepEqual(agentsWithChanges(p).map((a) => a.agent), ["codex"]);
});

test("signs follow the legend: + adds, ~ alters, − removes", () => {
  assert.equal(op("add").sign, "+");
  for (const a of ["update", "overwrite", "secret_changed", "adopt"]) assert.equal(op(a).sign, "~");
  for (const a of ["remove", "forget"]) assert.equal(op(a).sign, "−");
  assert.equal(op("desconhecida").kind, "keep");
});

test("commits are shown with seven characters", () => {
  assert.equal(shortSha("8d41e07abcdef"), "8d41e07");
  assert.equal(shortSha(null), "");
});

test("skipped lines split at the first colon", () => {
  assert.deepEqual(splitSkipped("antigravity: agy não encontrado no PATH"), { who: "antigravity", reason: "agy não encontrado no PATH" });
  assert.deepEqual(splitSkipped("sem motivo"), { who: "", reason: "sem motivo" });
});

test("failures carry the real output", () => {
  const row = describe({ event: "item_failed", agent: "codex", kind: "plugin", name: "linear", error: "codex plugin: exit 1" });
  assert.equal(row.state, "fail");
  assert.equal(row.output, "codex plugin: exit 1");
  assert.equal(describe({ event: "written", agent: "claude", kind: "mcp", name: "github", action: "add" }).note, "adicionado");
});

test("the note does not repeat what the pill says", () => {
  assert.equal(describe({ event: "item_failed", agent: "codex", kind: "plugin", name: "linear", error: "x" }).note, undefined);
  assert.equal(describe({ event: "state_save_failed", error: "x" }).note, undefined);
});

test("the cleanup line agrees in number", () => {
  assert.equal(describe({ event: "cleaned", count: 1 }).title, "Limpeza: 1 item sem uso ou antigo removido");
  assert.equal(describe({ event: "cleaned", count: 2 }).title, "Limpeza: 2 itens sem uso ou antigos removidos");
  assert.equal(plural(0, "build", "builds"), "0 builds");
});

test("what failed comes first, and the start of a build is not a result", () => {
  const { failed, rest } = splitRows([
    { event: "build_started", name: "linear", sha: "a1b2c3d" },
    { event: "written", agent: "claude", kind: "mcp", name: "github", action: "add" },
    { event: "item_failed", agent: "claude", kind: "skill", name: "review", error: "x" },
    { event: "written", agent: "claude", kind: "skill", name: "commit", action: "add" },
  ]);
  assert.deepEqual(failed.map((r) => r.title), ["claude · skill review"]);
  assert.deepEqual(rest.map((r) => r.title), ["claude · mcp github", "claude · skill commit"]);
});

test("the same commit with changes left is pending, not an arrow", () => {
  const some = [{ agent: "claude", changes: [change("add")] }];
  assert.equal(isPending({ ...plan(some), applied: "8d41e07a" }), true);
  assert.equal(isPending({ ...plan(some), applied: "3f2a9c1" }), false);
  assert.equal(isPending({ ...plan(some), applied: null }), false);
  assert.equal(isPending({ ...plan([{ agent: "claude", changes: [change("conflict")] }]), applied: "8d41e07a" }), false);
});

test("the summary counts what was written, skipped and failed", () => {
  const applied = {
    events: [{ event: "written" }, { event: "written" }, { event: "item_failed" }],
    skipped: ["antigravity: agy não encontrado no PATH"],
    failures: 1,
  };
  assert.deepEqual(summarize(applied), { applied: 2, skipped: 1, failed: 1 });
});

test("plural of mudança", () => {
  assert.equal(changes(1), "1 mudança");
  assert.equal(changes(3), "3 mudanças");
});

test("the closing line agrees in number", () => {
  assert.equal(closing({ applied: 5, skipped: 1, failed: 0 }), "5 aplicados · 1 pulado · 0 falhas");
  assert.equal(closing({ applied: 1, skipped: 0, failed: 1 }), "1 aplicado · 0 pulados · 1 falha");
});

test("the review sends each build shown with its name, sha and the digest of its commands", () => {
  const build = { name: "linear", repo: "r", git_ref: "v1", sha: "a1b2c3d4", commands: ["git clone https://***@h.io/dep.git"], commands_digest: "9f2c", origin: null };
  assert.deepEqual(reviewed(plan([], [build])), [{ name: "linear", sha: "a1b2c3d4", commands_digest: "9f2c" }]);
});

test("the review of a plan without builds sends none", () => {
  assert.deepEqual(reviewed(plan([])), []);
});

test("an apply refused before writing says nothing was applied", () => {
  assert.equal(nothingApplied("apply: o build linear mudou desde a revisao (a1b2c3d -> 9f8e7d6): nada foi aplicado; revise de novo"), true);
  assert.equal(nothingApplied("o repo mudou desde a revisao (8d41e07 -> 3f2a9c1): nada foi aplicado; revise de novo"), true);
  assert.equal(nothingApplied("1 build executa codigo de terceiros e nao foi confirmado: nada foi aplicado"), true);
});

test("an apply refused while the app installs an update says nothing was applied", () => {
  assert.equal(nothingApplied("O agsync está instalando uma atualização. Nada foi alterado. Próximo passo: espere o app reabrir e tente de novo."), true);
});

test("an apply that stopped for another reason may have written something", () => {
  assert.equal(nothingApplied("apply: git fetch: Permission denied (publickey)."), false);
  assert.equal(nothingApplied(""), false);
});

test("every refusal of ensure_reviewed in the core counts as nothing applied", () => {
  const refusals = [
    "o repo mudou desde a revisao (8d41e07 -> 3f2a9c1): nada foi aplicado; revise de novo",
    "o build linear nao estava na revisao: nada foi aplicado; revise de novo",
    "o build linear mudou desde a revisao (a1b2c3d -> 9f8e7d6): nada foi aplicado; revise de novo",
    "os comandos do build linear mudaram desde a revisao: nada foi aplicado; revise de novo",
    "1 build executa codigo de terceiros e nao foi confirmado: nada foi aplicado",
    "2 builds executam codigo de terceiros e nao foi confirmado: nada foi aplicado",
  ];
  for (const text of refusals) {
    assert.equal(nothingApplied(text), true, text);
  }
});

test("every refusal of the rollback in the core counts as nothing applied", () => {
  assert.equal(nothingApplied("o historico mudou desde a revisao (a1b2c3d -> 8d41e07 virou 3f2a9c1 -> a1b2c3d): nada foi aplicado; revise de novo"), true);
  assert.equal(nothingApplied("a revisao nao mandou os commits do rollback: nada foi aplicado; revise de novo"), true);
});

test("the context the core or the desktop puts before the refusal does not hide it", () => {
  assert.equal(nothingApplied("apply: o repo mudou desde a revisao (8d41e07 -> 3f2a9c1): nada foi aplicado; revise de novo"), true);
  assert.equal(nothingApplied("rollback: apply: 1 build executa codigo de terceiros e nao foi confirmado: nada foi aplicado"), true);
});

test("a failure after writing started does not count as nothing applied", () => {
  assert.equal(nothingApplied("apply: build linear: o comando saiu com codigo 1"), false);
  assert.equal(nothingApplied("apply: nao foi possivel escrever ~/.claude/CLAUDE.md: Acesso negado. (os 0 aplicados antes ficaram)"), false);
  assert.equal(nothingApplied("apply: git fetch: Could not resolve host: github.com"), false);
  assert.equal(nothingApplied("o apply nao terminou"), false);
});

test("the match is on the whole phrase, not on a word of it", () => {
  assert.equal(nothingApplied("nada"), false);
  assert.equal(nothingApplied("foi aplicado"), false);
  assert.equal(nothingApplied("algo foi aplicado; nada mais"), false);
});

test("the phrase in the middle of a later failure is not a refusal", () => {
  assert.equal(nothingApplied("build linear: npm ci: arquivo 'nada foi aplicado.txt' nao encontrado (exit 1)"), false);
});
