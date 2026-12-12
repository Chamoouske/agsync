import assert from "node:assert/strict";
import { test } from "node:test";

globalThis.location = { search: "?saude=sem-cli" };
const { mock } = await import("./mock.js");

test("without the CLI the doctor does not check the schedule and does not send the user to agsync doctor", async () => {
  const answer = await mock("health");
  assert.equal(answer.schedule_checked, false);
  const line = answer.report.checks.find((c) => /agendamento nao verificado/.test(c.text));
  assert.equal(line.level, "info");
  assert.ok(!line.text.includes("agsync doctor"), line.text);
  assert.match(line.text, /`agsync init`/);
});
