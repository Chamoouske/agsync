import assert from "node:assert/strict";
import { test } from "node:test";
import { fixLabel, levelOf, reinstallSummary, summary } from "./diagnostico.js";

const check = (level, extra = {}) => ({ level, text: `check ${level}`, ...extra });

test("each level has the word of the CLI and a pill; an unknown one reads as info", () => {
  assert.deepEqual(levelOf("ok"), { label: "ok", pill: "ok" });
  assert.deepEqual(levelOf("warn"), { label: "aviso", pill: "warn" });
  assert.deepEqual(levelOf("problem"), { label: "problema", pill: "bad" });
  assert.equal(levelOf("novo").pill, "info");
});

test("only a schedule fix has a button, and it is called as the issue says", () => {
  assert.equal(fixLabel("schedule"), "Reinstalar agendamento");
  assert.equal(fixLabel(undefined), null);
  assert.equal(fixLabel("outro"), null);
});

test("the summary counts problems first, then warnings, and says there is no problem only then", () => {
  assert.deepEqual(summary({ checks: [check("ok")], complete: true, error: null }), { kind: "ok", text: "Nenhum problema." });
  assert.deepEqual(summary({ checks: [check("ok"), check("warn")], complete: true, error: null }), { kind: "warn", text: "1 aviso." });
  assert.deepEqual(summary({ checks: [check("problem"), check("problem"), check("warn")], complete: true, error: null }), { kind: "bad", text: "2 problemas, 1 aviso." });
  assert.deepEqual(summary({ checks: [check("problem")], complete: true, error: null }), { kind: "bad", text: "1 problema." });
});

test("a doctor that stopped early never says everything is fine", () => {
  const stopped = summary({ checks: [check("ok")], complete: false, error: "ler machine.toml" });
  assert.equal(stopped.kind, "warn");
  assert.notEqual(stopped.text, "Nenhum problema.");
});

test("reinstalling says the diagnosis is updated, or the warning with the terminal command", () => {
  const done = reinstallSummary({ status: "scheduled", exe: "agsync", minutes: 15, notes: [] });
  assert.equal(done.ok, true);
  assert.equal(done.title, "Agendamento reinstalado. Diagnóstico atualizado.");
  const bad = reinstallSummary({ status: "failed", reason: "acesso negado" });
  assert.equal(bad.ok, false);
  assert.match(bad.title, /agsync schedule install/);
  assert.equal(bad.detail, "acesso negado");
});
