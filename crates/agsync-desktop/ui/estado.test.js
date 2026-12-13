import assert from "node:assert/strict";
import { test } from "node:test";
import { ago, alerts, appliedStamp, counters, describeCheck, itemStatus, lastCheck, nextCheck, review, situation, span, stamp, unchecked } from "./estado.js";

const NOW = Date.parse("2026-11-30T12:00:00Z");

/** A PanelView with what each test cares about. */
function panel(extra = {}) {
  return {
    configured: true,
    repo: { repo: "r", git_ref: "main", profiles: [], applied: "3f2a9c1", applied_at: null, remote: "8d41e07", checked_at: "2026-11-30T11:50:00Z", check_interval_minutes: 15 },
    agents: [],
    items: [],
    pending: null,
    changes: 0,
    manual: 0,
    ...extra,
  };
}

const changesPending = (builds = []) => ({ commit: "8d41e07", checked_at: "x", sources: [], kind: "changes", agents: {}, builds });

test("a span is rounded down to its largest unit", () => {
  assert.equal(span(30_000), "menos de 1 min");
  assert.equal(span(59 * 60_000), "59 min");
  assert.equal(span(2 * 3_600_000 + 40 * 60_000), "2 h");
  assert.equal(span(86_400_000), "1 dia");
  assert.equal(span(3 * 86_400_000), "3 dias");
});

test("how long ago is written like the prototype: há 2 h", () => {
  assert.equal(ago("2026-11-30T09:55:00Z", NOW), "há 2 h");
  assert.equal(ago("2026-11-30T11:49:00Z", NOW), "há 11 min");
  assert.equal(ago("2026-11-30T11:59:40Z", NOW), "agora");
  assert.equal(ago("2026-11-30T12:05:00Z", NOW), "agora", "relógio um pouco adiantado");
});

test("no check, or a time that cannot be read, is no time at all", () => {
  assert.equal(ago(null, NOW), null);
  assert.equal(ago("ontem", NOW), null);
  assert.equal(nextCheck(null, 15, NOW), null);
});

test("the next check is the last one plus the interval", () => {
  assert.deepEqual(nextCheck("2026-11-30T11:50:00Z", 15, NOW), { text: "daqui a 5 min", late: false });
});

test("a check a little late is just late; a long overdue one blames the scheduler", () => {
  const late = nextCheck("2026-11-30T11:35:00Z", 15, NOW);
  assert.deepEqual(late, { text: "previsto há 10 min", late: true });
  const long = nextCheck("2026-11-30T08:00:00Z", 15, NOW);
  assert.equal(long.late, true);
  assert.match(long.text, /^previsto há 3 h; o agendador pode não estar ativo/);
});

test("the pill says what is the matter, most serious first", () => {
  assert.deepEqual(situation(panel()), { kind: "ok", label: "em dia" });
  assert.deepEqual(situation(panel({ changes: 3, pending: changesPending() })), { kind: "warn", label: "3 mudanças pendentes" });
  assert.deepEqual(situation(panel({ changes: 1, pending: changesPending() })), { kind: "warn", label: "1 mudança pendente" });
  const bad = panel({ pending: { commit: "x", checked_at: "x", sources: [], kind: "invalid", line: 4, reason: "linha 4: x" } });
  assert.deepEqual(situation(bad), { kind: "bad", label: "agsync.yaml inválido" });
  const never = panel();
  never.repo.applied = null;
  assert.deepEqual(situation(never), { kind: "info", label: "nunca aplicado" });
  const unchecked = panel();
  unchecked.repo.checked_at = null;
  assert.equal(situation(unchecked), null, "o banner e \"Última verificação: nunca\" já dizem");
});

test("an invalid agsync.yaml outranks pending changes", () => {
  const both = panel({ changes: 2, pending: { commit: "x", checked_at: "x", sources: [], kind: "invalid", line: null, reason: "x" } });
  assert.equal(situation(both).kind, "bad");
});

test("each situation of an item has its own pill", () => {
  assert.deepEqual(itemStatus({ status: "up_to_date" }), { kind: "ok", label: "em dia" });
  assert.deepEqual(itemStatus({ status: "changed" }), { kind: "warn", label: "mudou no repo" });
  assert.deepEqual(itemStatus({ status: "new" }), { kind: "info", label: "novo" });
  assert.deepEqual(itemStatus({ status: "manual" }), { kind: "warn", label: "manual com mesmo nome" });
  assert.deepEqual(itemStatus({ status: "skipped" }), { kind: "info", label: "pulado" });
  assert.equal(itemStatus({ status: "desconhecida" }).label, "em dia");
});

test("the counters lead to the review, and skipped leads nowhere yet", () => {
  const data = panel({ changes: 3, manual: 1, items: [{ status: "skipped" }, { status: "skipped" }, { status: "new" }] });
  assert.deepEqual(counters(data), [
    { id: "pendentes", count: 3, label: "pendentes", to: "#revisao" },
    { id: "manuais", count: 1, label: "manual", to: "#revisao" },
    { id: "pulados", count: 2, label: "pulados", to: null },
  ]);
});

test("Revisar is open with something pending and closed, saying why, without", () => {
  assert.deepEqual(review(panel({ changes: 5, pending: changesPending() })), { enabled: true, label: "Revisar 5 mudanças", reason: "" });
  assert.equal(review(panel({ changes: 1, pending: changesPending() })).label, "Revisar 1 mudança");
  assert.deepEqual(review(panel()), { enabled: false, label: "Revisar", reason: "Nada a revisar" });
  const bad = panel({ pending: { commit: "x", checked_at: "x", sources: [], kind: "invalid", line: null, reason: "x" } });
  assert.equal(review(bad).enabled, false);
  assert.equal(review(bad).reason, "agsync.yaml inválido");
});

test("third-party builds and manual installs are the alerts", () => {
  const data = panel({
    changes: 2,
    manual: 2,
    pending: changesPending([{ name: "linear", repo: "r", sha: "a" }, { name: "docs", repo: "r", sha: "b" }]),
  });
  assert.deepEqual(alerts(data).map((a) => a.kind), ["bad", "warn"]);
  assert.match(alerts(data)[0].text, /^2 builds executam código de terceiros nesta máquina: linear, docs\.$/);
  assert.match(alerts(data)[1].text, /^2 instalações manuais têm o mesmo nome .* ficam como estão/);
  assert.deepEqual(alerts(panel()), []);
  assert.match(alerts(panel({ manual: 1 }))[0].text, /^1 instalação manual tem o mesmo nome .* fica como está/);
});

test("a check says whether it ran, and whether it reached the repo", () => {
  assert.match(describeCheck({ outcome: "busy" }).note, /nada foi feito/);
  assert.deepEqual(describeCheck({ outcome: "done", text: "sem novidade em 8d41e07" }), { note: "Verificação concluída.", problem: null });
  assert.deepEqual(describeCheck({ outcome: "done", text: "agsync: 3 mudancas pendentes (ffc2726); rode `agsync apply` (notificado)" }), { note: "Verificação concluída.", problem: null });
  const out = describeCheck({ outcome: "done", text: "remoto inacessivel, nada mudou: fatal: nao achei" });
  assert.deepEqual(out, { note: "", problem: "remoto inacessivel, nada mudou: fatal: nao achei" });
  assert.equal(describeCheck({ outcome: "done", text: "snapshot de 8d41e07 falhou, nada mudou: x" }).problem !== null, true);
  const accented = describeCheck({ outcome: "done", text: "remoto inacessível, nada mudou: fatal: não achei" });
  assert.deepEqual(accented, { note: "", problem: "remoto inacessível, nada mudou: fatal: não achei" });
});

test("a machine no check has ever read is not up to date, it is unknown", () => {
  const data = panel();
  data.repo.checked_at = null;
  assert.equal(unchecked(data), true);
  assert.deepEqual(review(data), { enabled: false, label: "Revisar", reason: "Use Verificar agora primeiro" });
  assert.equal(unchecked(panel()), false);
  assert.equal(unchecked({ ...data, changes: 2 }), false, "com pendência, o banner de pendência vale");
});

test("the last check reads 'há 2 h', or 'nunca' when check.log has no line", () => {
  assert.equal(lastCheck("2026-11-30T09:55:00Z", NOW), "há 2 h");
  assert.equal(lastCheck(null, NOW), "nunca");
  assert.equal(lastCheck(undefined, NOW), "nunca");
});

test("the time of the applied commit says it is when agsync applied it, not the commit date", () => {
  assert.match(appliedStamp("2026-11-29T09:13:00Z"), /^aplicado em \d{2}\/\d{2}\/2026 \d{2}:\d{2}$/);
});

test("without a time of the last apply there is no label at all", () => {
  assert.equal(appliedStamp(null), null);
  assert.equal(appliedStamp(undefined), null);
  assert.equal(appliedStamp("ontem"), null);
});

test("the applied label keeps the very time stamp() gives for state.json, so the value is unchanged", () => {
  const iso = "2026-11-29T09:13:00Z";
  assert.equal(appliedStamp(iso), `aplicado em ${stamp(iso)}`);
  assert.equal(appliedStamp("2026-11-29T09:13:00+00:00"), appliedStamp(iso));
});

test("the applied label shows the time of the apply and never the label twice", () => {
  const label = appliedStamp("2026-11-29T09:13:00Z");
  assert.equal(label.split("aplicado em").length, 2);
  assert.match(label, /\d{2}:\d{2}$/);
});

test("an empty or garbage time of the last apply gives no label", () => {
  assert.equal(appliedStamp(""), null);
  assert.equal(appliedStamp("2026-13-45T99:99:99Z"), null);
  assert.equal(appliedStamp("não é data"), null);
});
