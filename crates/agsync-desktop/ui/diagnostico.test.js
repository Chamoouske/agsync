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
  assert.deepEqual(summary({ ...clean, checks: [check("problem"), check("warn")] }, false), { kind: "bad", text: "1 problema, 1 aviso. O agendamento não foi verificado aqui." });
  assert.equal(summary({ ...clean, checks: [check("problem")] }, true).text, "1 problema.");
  assert.equal(summary({ ...clean, complete: false }, false).text, "O diagnóstico parou antes do fim. O agendamento não foi verificado aqui.");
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

test("reinstalling says the diagnosis is updated", () => {
  const done = reinstallSummary({ status: "scheduled", exe: "agsync", minutes: 15, notes: [] });
  assert.equal(done.ok, true);
  assert.equal(done.title, "Agendamento reinstalado. Diagnóstico atualizado.");
  assert.equal(done.next, "");
});

test("a failed reinstall reads the real output as one sentence and a next step, never the raw output", () => {
  const cases = [
    ["schtasks /Create: acesso negado", "O sistema negou permissão para registrar o agendamento.", /agsync schedule install/],
    ["executar systemctl --user: Failed to connect to bus", "O agendador do sistema recusou o registro do agendamento.", /agsync schedule install/],
    ["crontab - saiu com exit status: 1", "O agendador do sistema recusou o registro do agendamento.", /agsync schedule install/],
    ["a CLI agsync não está ao lado do app (C:\\app\\agsync.exe); rode agsync init no terminal", "A CLI agsync não está ao lado do app, e é ela que o agendamento roda.", /agsync init/],
    ["o AppImage leva a CLI agsync só para dentro dele; instale o deb", "A CLI agsync não está ao lado do app, e é ela que o agendamento roda.", /agsync init/],
    ["check_interval_minutes = 0 em /home/eu/.config/agsync/machine.toml", "O intervalo do check em machine.toml é 0.", /check_interval_minutes/],
    ["machine.toml: TOML parse error at line 3\ncheck_interval_minutes = -1\ninvalid value", "O sistema não deixou registrar o agendamento.", /agsync schedule install/],
    ["sem `systemctl --user` funcional nem `crontab`: o `agsync hook` dispara o check quando o shell abre", "Esta máquina não tem agendador para o check (nem systemd de usuário nem crontab).", /agsync hook/],
    ["A reinstalação do agendamento não respondeu em 30 s", "A reinstalação do agendamento não respondeu a tempo.", /Rodar diagnóstico/],
    ["gravar C:\\x\\task.xml: caminho sem pasta pai", "O sistema não deixou registrar o agendamento.", /agsync schedule install/],
  ];
  for (const [reason, title, next] of cases) {
    const bad = reinstallSummary({ status: "failed", reason });
    assert.equal(bad.ok, false, reason);
    assert.equal(bad.title, title, reason);
    assert.match(bad.next, /^Próximo passo: /, reason);
    assert.match(bad.next, next, reason);
    assert.match(bad.next, /log do app/, reason);
    assert.ok(!`${bad.title} ${bad.next}`.includes(reason), reason);
  }
});
