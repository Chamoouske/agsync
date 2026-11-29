import assert from "node:assert/strict";
import { test } from "node:test";
import { describeFailure, failureKey, isNoise, NEXT_STEP, repeated } from "./erro.js";
import { TimeoutError, TIMEOUT_MS, withTimeout } from "./ipc.js";

test("an Error shows its own message, and its stack goes to the log", () => {
  const error = new TypeError("Cannot read properties of null (reading 'flatMap')");
  const { output, stack } = describeFailure(error);
  assert.equal(output, "Cannot read properties of null (reading 'flatMap')");
  assert.match(stack, /TypeError/);
});

test("what Tauri rejects with is plain text, shown as it is", () => {
  assert.deepEqual(describeFailure("git ls-remote falhou: Permission denied"), { output: "git ls-remote falhou: Permission denied", stack: "" });
});

test("anything else a promise was rejected with is still shown", () => {
  assert.equal(describeFailure({ code: 7 }).output, '{"code":7}');
  assert.equal(describeFailure(undefined).output, "undefined");
  assert.equal(describeFailure(new Error("")).output, "Error");
  const loop = {};
  loop.self = loop;
  assert.equal(describeFailure(loop).output, "[object Object]");
});

test("layout noise and empty messages are not failures", () => {
  assert.equal(isNoise("ResizeObserver loop completed with undelivered notifications."), true);
  assert.equal(isNoise("   "), true);
  assert.equal(isNoise("Cannot read properties of null"), false);
});

test("the same failure from the same place is one banner, counting", () => {
  assert.equal(failureKey("erro", "boom"), failureKey("erro", "boom"));
  assert.notEqual(failureKey("erro", "boom"), failureKey("promessa", "boom"));
  assert.equal(repeated(1), "");
  assert.equal(repeated(3), " (×3)");
});

test("the next step names the log and the terminal", () => {
  assert.match(NEXT_STEP, /recarregue o app/);
  assert.match(NEXT_STEP, /abra o log/);
  assert.match(NEXT_STEP, /agsync status/);
});

test("a command that answers in time is not touched", async () => {
  assert.equal(await withTimeout(Promise.resolve(42), 1000, "x"), 42);
  await assert.rejects(withTimeout(Promise.reject(new Error("real")), 1000, "x"), /real/);
});

test("a command that never answers fails with a timeout, not a frozen screen", async () => {
  await assert.rejects(
    withTimeout(new Promise(() => {}), 20, "status não respondeu em 0 s"),
    (error) => error instanceof TimeoutError && error.message === "status não respondeu em 0 s",
  );
});

test("the default time to answer is two minutes", () => {
  assert.equal(TIMEOUT_MS, 120_000);
});
