import assert from "node:assert/strict";
import { test } from "node:test";

globalThis.location = { search: "?saude=sem-agendador" };
const { mock } = await import("./mock.js");

test("without a scheduler the reinstall answers failed with a reason and the doctor still ran", async () => {
  const answer = await mock("reinstall_schedule");
  assert.equal(answer.scheduling.status, "failed");
  assert.match(answer.scheduling.reason, /acesso negado/);
  assert.ok(Array.isArray(answer.health.report.checks));
  assert.equal(answer.health.schedule_checked, true);
});
