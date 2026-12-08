import assert from "node:assert/strict";
import { test } from "node:test";

globalThis.location = { search: "?bandeja=instalador" };
const { mock } = await import("./mock.js");

test("the deb scenario keeps pointing to the release: the app does not update itself", async () => {
  const view = await mock("tray");
  assert.equal(view.installer, true);
  assert.equal(view.app_update, false);
});
