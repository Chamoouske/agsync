import assert from "node:assert/strict";
import { test } from "node:test";
import { fixLabel, fixOf, levelOf, reinstallSummary, summary } from "./diagnostico.js";

const check = (level, extra = {}) => ({ level, text: `check ${level}`, ...extra });

test("each level has the word of the CLI and a pill; an unknown one reads as info", () => {
  assert.deepEqual(levelOf("ok"), { label: "ok", pill: "ok" });
  assert.deepEqual(levelOf("warn"), { label: "aviso", pill: "warn" });
  assert.deepEqual(levelOf("problem"), { label: "problema", pill: "bad" });
  assert.equal(levelOf("novo").pill, "info");
});

test("a schedule fix and a secret fix have a button, each called as the issue says", () => {
  assert.equal(fixLabel("schedule"), "Reinstalar agendamento");
  assert.equal(fixLabel({ secret: "TOKEN" }), "Definir segredo");
  assert.deepEqual(fixOf({ secret: "TOKEN" }), { kind: "secret", name: "TOKEN" });
  assert.equal(fixLabel(undefined), null);
  assert.equal(fixLabel("outro"), null);
  assert.equal(fixLabel({ secret: "" }), null);
});

test("without a CLI to judge the schedule the summary says so and is not green", () => {
  const clean = { checks: [check("ok"), check("info")], complete: true, error: null };
  assert.deepEqual(summary(clean, false), { kind: "info", text: "Nenhum problema. O agendamento não foi verificado aqui." });
  assert.deepEqual(summary(clean, true), { kind: "ok", text: "Nenhum problema." });
  assert.equal(summary({ ...clean, checks: [check("warn")] }, false).text, "1 aviso. O agendamento não foi verificado aqui.");
  assert.equal(summary({ ...clean, checks: [check("problem")] }, false).text, "1 problema.");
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
