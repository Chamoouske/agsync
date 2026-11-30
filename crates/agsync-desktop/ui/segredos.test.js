import assert from "node:assert/strict";
import { test } from "node:test";
import { actionOf, needsConfirmation, nameError, savedText, sourceOf, usedBy, valueError } from "./segredos.js";

const row = (source, extra = {}) => ({ name: "TOKEN", source, in_file: source === "file", used_by: [], ...extra });

test("each origin has its word of the table, and an unknown one reads as missing", () => {
  assert.equal(sourceOf("file").label, "secrets.env");
  assert.equal(sourceOf("env").label, "ambiente");
  assert.equal(sourceOf("missing").label, "ausente");
  assert.equal(sourceOf("outro").label, "ausente");
});

test("the file one can be replaced, the missing one defined, and the environment one only informs", () => {
  assert.deepEqual(actionOf(row("file")), { kind: "replace", label: "Trocar valor" });
  assert.deepEqual(actionOf(row("missing")), { kind: "define", label: "Definir" });
  assert.equal(actionOf(row("env")).kind, "info");
  assert.match(actionOf(row("env")).label, /ambiente/);
});

test("who uses a secret is listed, or a dash", () => {
  assert.equal(usedBy(row("file", { used_by: ["mcp context7", "mcp github"] })), "mcp context7, mcp github");
  assert.equal(usedBy(row("file")), "—");
});

test("a name is letters, digits and underscore, and does not start with a digit", () => {
  for (const good of ["A", "_x", "GITHUB_TOKEN", "a1_B2"]) assert.equal(nameError(good), "", good);
  for (const bad of ["", "dois nomes", "1ABC", "A-B", "nome.x", "ação"]) assert.equal(nameError(bad), "Use só letras, números e _.", bad);
});

test("an empty value is not saved, and anything else is", () => {
  assert.equal(valueError(""), "Informe o valor.");
  assert.equal(valueError(" "), "");
});

test("only a value that secrets.env has asks before being replaced, and only once", () => {
  const rows = [row("file", { name: "A" }), row("env", { name: "B", in_file: true }), row("env", { name: "C", in_file: false }), row("missing", { name: "D" })];
  assert.equal(needsConfirmation(rows, "A", ""), true);
  assert.equal(needsConfirmation(rows, "A", "A"), false);
  assert.equal(needsConfirmation(rows, "B", ""), true);
  assert.equal(needsConfirmation(rows, "C", ""), false);
  assert.equal(needsConfirmation(rows, "D", ""), false);
  assert.equal(needsConfirmation(rows, "NOVO", ""), false);
});

test("the saved line has the name and says the value is not shown again", () => {
  assert.equal(savedText("TOKEN"), "Segredo TOKEN gravado. O valor não é mostrado de novo.");
});
