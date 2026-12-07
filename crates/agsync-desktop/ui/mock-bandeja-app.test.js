import assert from "node:assert/strict";
import { test } from "node:test";

globalThis.location = { search: "?bandeja=app" };
const { mock } = await import("./mock.js");

test("the app scenario updates itself and the tray does not run the update by itself", async () => {
  const view = await mock("tray");
  assert.equal(view.app_update, true);
  assert.equal(view.scoop, false);
  assert.equal(view.newer, "0.20.0");
  assert.equal(view.current, "0.19.1");
});

test("update_app progress never goes backwards and ends in the install", async () => {
  const steps = [];
  await mock("update_app", {}, (step) => steps.push(step));
  const downloads = steps.filter((s) => s.kind === "downloading");
  assert.ok(downloads.length > 1);
  for (let i = 1; i < downloads.length; i += 1) {
    assert.ok(downloads[i].downloaded > downloads[i - 1].downloaded);
  }
  assert.equal(steps.at(-1).kind, "installing");
});
