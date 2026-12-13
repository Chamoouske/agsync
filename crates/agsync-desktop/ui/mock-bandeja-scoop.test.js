import assert from "node:assert/strict";
import { test } from "node:test";

globalThis.location = { search: "?bandeja=scoop" };
const { mock } = await import("./mock.js");

test("installed by Scoop, the mock refuses update_app like the app and keeps the newer version", async () => {
  await assert.rejects(mock("update_app", {}, () => {}), /não se atualiza sozinho/);
  const view = await mock("tray");
  assert.equal(view.newer, "0.20.0");
  assert.equal(view.scoop, true);
  assert.equal(view.app_update, false);
});
