import assert from "node:assert/strict";
import { test } from "node:test";
import { actionOf, createForm, needsConfirmation, nameError, savedText, sourceOf, usedBy, valueError } from "./segredos.js";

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

/** A field as the form sees it: a value and a focus. */
const field = (value = "") => ({ value, focused: 0, focus() { this.focused += 1; } });

function formWith(valueTyped) {
  const name = field();
  const value = field(valueTyped);
  const resets = [];
  return { name, value, resets, form: createForm({ name, value, reset: () => resets.push(1) }) };
}

test("choosing another secret empties the Valor field, so a value typed for one is never saved for another", () => {
  const { name, value, form, resets } = formWith("valor-digitado-para-A");
  form.define("OUTRO");
  assert.equal(name.value, "OUTRO");
  assert.equal(value.value, "");
  assert.equal(resets.length, 1);
  assert.equal(name.focused, 1);
});

test("replacing starts from an empty Valor too, focuses it and remembers the agreement", () => {
  const { value, name, form } = formWith("valor-antigo");
  form.define("TOKEN", { replacing: true });
  assert.equal(value.value, "");
  assert.equal(value.focused, 1);
  assert.equal(name.focused, 0);
  assert.equal(form.confirmed, "TOKEN");
  form.define("OUTRO");
  assert.equal(form.confirmed, "");
});

test("leaving the screen empties the Valor field and forgets the agreement", () => {
  const { value, form } = formWith("valor-que-ficou");
  form.agree("TOKEN");
  form.leave();
  assert.equal(value.value, "");
  assert.equal(form.confirmed, "");
});
