import assert from "node:assert/strict";
import { test } from "node:test";
import { installDom } from "./dom-de-teste.js";

installDom(async () => null);
const { el, withHidden } = await import("./dom.js");

function hiddenParts(node) {
  return node.querySelectorAll("[aria-label]").filter((n) => n.getAttribute("aria-label") === "dados ocultos");
}

test("each *** is read as 'dados ocultos' and the visible text stays the same", () => {
  const node = el("span", {}, ...withHidden("https://***@h.io/a.git · https://***@g.io"));
  assert.equal(node.textContent, "https://***@h.io/a.git · https://***@g.io");
  const parts = hiddenParts(node);
  assert.equal(parts.length, 2);
  assert.ok(parts.every((p) => p.textContent === "***" && p.getAttribute("role") === "img"));
});

test("a text with nothing hidden is left as plain text", () => {
  const node = el("span", {}, ...withHidden("git@github.com:a/b.git · main"));
  assert.equal(node.textContent, "git@github.com:a/b.git · main");
  assert.equal(hiddenParts(node).length, 0);
});

test("a text starting or ending with *** keeps the order and no empty strings", () => {
  const out = withHidden("***@h.io/***");
  assert.equal(out.length, 3);
  assert.equal(typeof out[1], "string");
  assert.equal(out[1], "@h.io/");
  assert.equal(el("span", {}, ...out).textContent, "***@h.io/***");
});

test("adjacent *** become one span each, with nothing between them", () => {
  const out = withHidden("a******b");
  assert.deepEqual(out.map((p) => typeof p), ["string", "object", "object", "string"]);
  assert.equal(el("span", {}, ...out).textContent, "a******b");
  assert.equal(hiddenParts(el("span", {}, ...out)).length, 2);
});

test("an empty text gives no children", () => {
  assert.deepEqual(withHidden(""), []);
});

test("only *** gives a single hidden span", () => {
  const out = withHidden("***");
  assert.equal(out.length, 1);
  assert.equal(out[0].getAttribute("aria-label"), "dados ocultos");
});

test("fewer than three asterisks are not hidden", () => {
  const node = el("span", {}, ...withHidden("a**b"));
  assert.equal(node.textContent, "a**b");
  assert.equal(hiddenParts(node).length, 0);
});
