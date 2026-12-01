import assert from "node:assert/strict";
import { test } from "node:test";
import { backupOwner, backupsNote, checkLevel, commitDate, itemsText, partial, rollback } from "./linha-do-tempo.js";

const commit = (sha) => ({ sha, committed_at: "2026-11-28T14:05:00Z" });
const data = (extra = {}) => ({
  configured: true,
  current: commit("8d41e07a1b2c"),
  previous: commit("3f2a9c1d2e3f"),
  items: 12,
  agents: 3,
  backups_dir: "~/.local/share/agsync/backups",
  backups: [],
  backups_total: 0,
  checks: [],
  ...extra,
});

test("each line of check.log has the word and the pill the issue asks", () => {
  assert.deepEqual(checkLevel("info"), { label: "info", pill: "info" });
  assert.deepEqual(checkLevel("pending"), { label: "pendência", pill: "warn" });
  assert.deepEqual(checkLevel("error"), { label: "erro", pill: "bad" });
  assert.equal(checkLevel("novo").label, "info");
});

test("the count of the applied commit reads in Portuguese, singular and plural", () => {
  assert.equal(itemsText(12, 3), "12 itens em 3 agentes");
  assert.equal(itemsText(1, 1), "1 item em 1 agente");
  assert.equal(itemsText(0, 0), "nenhum item escrito");
});

test("a commit without a cached git date says so instead of a blank", () => {
  assert.equal(commitDate(null), "data desconhecida");
  assert.match(commitDate("2026-11-28T14:05:00Z"), /^\d{2}\/\d{2}\/2026 \d{2}:\d{2}$/);
});

test("without a previous commit the button is off and says why", () => {
  const r = rollback(data({ previous: null }), true);
  assert.equal(r.enabled, false);
  assert.equal(r.label, "Voltar para o anterior");
  assert.match(r.reason, /^Sem commit anterior/);
});

test("with a previous commit the button names it, and runs only once the review can show it", () => {
  assert.deepEqual(rollback(data(), true), { enabled: true, label: "Voltar para 3f2a9c1", reason: "" });
  const off = rollback(data(), false);
  assert.equal(off.enabled, false);
  assert.match(off.reason, /agsync rollback/);
});

test("after a partial apply the previous commit is the current one (B -> B)", () => {
  assert.equal(partial(data()), false);
  assert.equal(partial(data({ previous: commit("8d41e07a1b2c") })), true);
  assert.equal(partial(data({ previous: null })), false);
  assert.equal(partial(data({ current: null, previous: null })), false);
});

test("a backup belongs to its agent, to the shell, or to no one", () => {
  assert.equal(backupOwner({ agent: "claude", file: "claude.json" }), "claude");
  assert.equal(backupOwner({ agent: null, file: "perfil do bash" }), "shell");
  assert.equal(backupOwner({ agent: null, file: "skill review" }), "—");
});

test("a list cut at the limit says how many there are", () => {
  assert.equal(backupsNote(data({ backups: [1, 2], backups_total: 2 })), "");
  assert.equal(backupsNote(data({ backups: [1, 2], backups_total: 73 })), "Mostrando os 2 mais recentes de 73 backups. Os outros estão na pasta.");
});

test("an unknown or missing level falls back to info", () => {
  assert.equal(checkLevel(undefined).pill, "info");
  assert.equal(checkLevel("").label, "info");
});

test("one item on several agents, and several items on one agent, keep their plurals", () => {
  assert.equal(itemsText(5, 1), "5 itens em 1 agente");
  assert.equal(itemsText(2, 2), "2 itens em 2 agentes");
});

test("an unparseable git date reads as unknown", () => {
  assert.equal(commitDate(""), "data desconhecida");
  assert.equal(commitDate("ontem"), "data desconhecida");
  assert.equal(commitDate(undefined), "data desconhecida");
});

test("a partial apply is only the same sha twice, never two different ones", () => {
  assert.equal(partial(data({ current: null, previous: commit("8d41e07a1b2c") })), false);
  assert.equal(partial(data({ previous: commit("8D41E07A1B2C") })), false);
  assert.equal(partial(data({ current: commit("a"), previous: commit("a") })), true);
});

test("the button of a partial apply still rolls back, to the same commit", () => {
  const same = data({ previous: commit("8d41e07a1b2c") });
  assert.deepEqual(rollback(same, true), { enabled: true, label: "Voltar para 8d41e07", reason: "" });
});

test("without a previous commit the reason wins over the review not being wired", () => {
  const r = rollback(data({ previous: null }), false);
  assert.equal(r.enabled, false);
  assert.match(r.reason, /^Sem commit anterior/);
  assert.doesNotMatch(r.reason, /terminal/);
});

test("a disabled button always carries a reason and an enabled one never does", () => {
  for (const previous of [null, commit("3f2a9c1d2e3f")]) {
    for (const wired of [true, false]) {
      const r = rollback(data({ previous }), wired);
      assert.equal(r.reason === "", r.enabled);
    }
  }
});

test("a backup with an agent keeps it even when the file looks like a shell profile", () => {
  assert.equal(backupOwner({ agent: "codex", file: "perfil do zsh" }), "codex");
  assert.equal(backupOwner({ agent: "", file: "perfil do zsh" }), "shell");
  assert.equal(backupOwner({ agent: null, file: "sistema antigo (migrate-legacy)" }), "—");
});

test("the note of a cut list appears only when there are more than shown", () => {
  assert.equal(backupsNote(data({ backups: [], backups_total: 0 })), "");
  assert.equal(backupsNote(data({ backups: [1], backups_total: 1 })), "");
  assert.equal(
    backupsNote(data({ backups: Array(50).fill(0), backups_total: 51 })),
    "Mostrando os 50 mais recentes de 51 backups. Os outros estão na pasta.",
  );
});

test("a level named like an object property still reads as info", () => {
  assert.equal(checkLevel("toString").label, "info");
  assert.equal(checkLevel("__proto__").label, "info");
});
