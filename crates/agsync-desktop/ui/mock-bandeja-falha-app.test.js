import assert from "node:assert/strict";
import { test } from "node:test";

globalThis.location = { search: "?bandeja=falha-app" };
const { mock } = await import("./mock.js");

test("falha-app offers the app's own update, like an NSIS, MSI or AppImage install", async () => {
  const view = await mock("tray");
  assert.equal(view.app_update, true);
  assert.equal(view.installer, true);
  assert.equal(view.newer, "0.20.0");
});

test("a bad signature fails update_app with a clear error and replaces nothing", async () => {
  const steps = [];
  await assert.rejects(
    mock("update_app", {}, (step) => steps.push(step)),
    /assinatura.*Nada foi trocado/,
  );
  assert.equal(steps.some((s) => s.kind === "installing"), false);
  const view = await mock("tray");
  assert.equal(view.newer, "0.20.0");
  assert.equal(view.current, "0.19.1");
  assert.equal(view.items.some((i) => i.id === "update"), true);
});
