import assert from "node:assert/strict";
import { test } from "node:test";
import { devScreens, screenFor, screens, visibleScreens } from "./screens.js";

const ids = (context) => visibleScreens(screens, context).map((s) => s.id);

test("Primeiro uso is in the menu only while the machine has no machine.toml", () => {
  assert.ok(ids({ configured: false }).includes("init"));
  assert.ok(!ids({ configured: true }).includes("init"));
  assert.ok(!ids({ configured: null }).includes("init"), "before the first read it is not shown, so it does not flash");
});

test("the other screens do not depend on the machine", () => {
  const others = screens.filter((s) => s.id !== "init").map((s) => s.id);
  for (const configured of [true, false, null]) {
    assert.deepEqual(ids({ configured }).filter((id) => id !== "init"), others);
  }
  assert.deepEqual(visibleScreens(devScreens, { configured: true }), devScreens);
});

test("a hidden screen falls back to the panel, a shown one is found", () => {
  assert.equal(screenFor("#init", visibleScreens(screens, { configured: true })).id, "painel");
  assert.equal(screenFor("#init", visibleScreens(screens, { configured: false })).id, "init");
});

test("Primeiro uso stays in the menu while the assistant runs, after it saved the machine.toml", () => {
  assert.ok(ids({ configured: true, wizard: true }).includes("init"));
  assert.ok(!ids({ configured: true, wizard: false }).includes("init"));
  assert.equal(screenFor("#init", visibleScreens(screens, { configured: true, wizard: true })).id, "init");
});

test("a hash with a step after the screen opens that screen", () => {
  assert.equal(screenFor("#bandeja/atualizar", screens).id, "bandeja");
  assert.equal(screenFor("#revisao", screens).id, "revisao");
});

test("an unknown hash falls back to the panel, also with a step", () => {
  assert.equal(screenFor("#nao-existe/atualizar", screens).id, "painel");
  assert.equal(screenFor("", screens).id, "painel");
});

test("a bare bandeja hash opens the Bandeja screen", () => {
  assert.equal(screenFor("#bandeja", screens).id, "bandeja");
});
