import assert from "node:assert/strict";
import { test } from "node:test";
import { describeFailure, failureKey, isNoise, NEXT_STEP, repeated } from "./erro.js";
import { invoke, SLOW_MS, TimeoutError, TIMEOUT_MS, withTimeout } from "./ipc.js";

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

test("the first failure builds the banner once; repeats and others only change its text", async () => {
  const nodes = [];
  const fake = (tag) => {
    const node = { tag, children: [], textContent: "", attrs: {}, listeners: {}, hidden: false, className: "" };
    node.append = (...c) => node.children.push(...c);
    node.prepend = (...c) => node.children.unshift(...c);
    node.setAttribute = (k, v) => (node.attrs[k] = v);
    node.addEventListener = (k, f) => (node.listeners[k] = f);
    node.querySelector = (sel) => nodes.find((n) => n.className.split(" ").includes(sel.slice(1)));
    node.remove = () => {};
    node.focus = () => {};
    nodes.push(node);
    return node;
  };
  globalThis.document = { createElement: fake };
  globalThis.window = { addEventListener() {} };
  const { mount, reportFailure } = await import("./erro.js?banner");
  const host = fake("main");
  mount(host);
  reportFailure("erro", new Error("primeira"));
  const banners = host.children.length;
  const alerts = nodes.filter((n) => n.attrs.role === "alert").length;
  reportFailure("erro", new Error("primeira"));
  reportFailure("erro", new Error("primeira"));
  reportFailure("erro", new Error("outra"));
  assert.equal(banners, 1);
  assert.equal(host.children.length, 1, "um banner só");
  assert.equal(nodes.filter((n) => n.attrs.role === "alert").length, alerts, "o alerta não é inserido de novo");
  const count = nodes.find((n) => n.className.includes("count"));
  const out = nodes.find((n) => n.className.includes("out"));
  assert.equal(out.textContent, "outra");
  assert.equal(count.textContent, "");
  reportFailure("erro", new Error("primeira"));
  assert.equal(out.textContent, "primeira");
  assert.equal(count.textContent, " (×4)");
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

test("the default time to answer is five minutes, and the screen says so after fifteen seconds", () => {
  assert.equal(TIMEOUT_MS, 300_000);
  assert.equal(SLOW_MS, 15_000);
});

/** A Tauri whose commands answer when the test says so. */
function fakeTauri() {
  const calls = [];
  globalThis.window = {
    __TAURI__: {
      core: {
        invoke(command, args) {
          if (command === "log_ui_error") {
            return Promise.resolve(); // the log line of a failure is not one of the calls under test
          }
          return new Promise((resolve, reject) => calls.push({ command, args, resolve, reject }));
        },
      },
    },
  };
  return calls;
}

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

test("the same read asked twice while it runs is one call, and both get its answer", async () => {
  const calls = fakeTauri();
  const first = invoke("status", { adopt: false });
  const second = invoke("status", { adopt: false });
  assert.equal(calls.length, 1);
  calls[0].resolve("plano");
  assert.deepEqual(await Promise.all([first, second]), ["plano", "plano"]);
  // Once it ended, the next read is a new call.
  const third = invoke("status", { adopt: false });
  assert.equal(calls.length, 2);
  calls[1].resolve("outro");
  assert.equal(await third, "outro");
});

test("another argument is another read", async () => {
  const calls = fakeTauri();
  const one = invoke("status", { adopt: false });
  const two = invoke("status", { adopt: true });
  assert.equal(calls.length, 2);
  calls.forEach((call) => call.resolve("ok"));
  await Promise.all([one, two]);
});

test("a read given up on is not thrown away: trying again joins it and gets the late answer", async () => {
  const calls = fakeTauri();
  await assert.rejects(
    invoke("status", { adopt: false }, undefined, { timeoutMs: 20 }),
    (error) => error instanceof TimeoutError && error.message === "A leitura do plano não respondeu em 0 s",
  );
  const again = invoke("status", { adopt: false }, undefined, { timeoutMs: 1000 });
  assert.equal(calls.length, 1, "nenhuma segunda leitura enquanto a primeira corre");
  calls[0].resolve("plano que chegou tarde");
  assert.equal(await again, "plano que chegou tarde");
});

test("a read that takes long says so once, and not when it is quick", async () => {
  const calls = fakeTauri();
  let slow = 0;
  const long = invoke("status", { adopt: false }, undefined, { slowMs: 10, onSlow: () => slow++ });
  await sleep(40);
  assert.equal(slow, 1);
  calls[0].resolve("ok");
  await long;
  const quick = invoke("status", { adopt: true }, undefined, { slowMs: 30, onSlow: () => slow++ });
  calls[1].resolve("ok");
  await quick;
  await sleep(50);
  assert.equal(slow, 1, "uma leitura rápida não avisa");
});

test("the apply has no deadline and is never joined to another", async () => {
  const calls = fakeTauri();
  const one = invoke("apply", { adopt: false }, undefined, { timeoutMs: 5 });
  const two = invoke("apply", { adopt: false }, undefined, { timeoutMs: 5 });
  assert.equal(calls.length, 2);
  await sleep(30);
  calls[0].resolve("a");
  calls[1].resolve("b");
  assert.deepEqual(await Promise.all([one, two]), ["a", "b"]);
});
