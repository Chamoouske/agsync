/**
 * What the secrets table and its form say, with no DOM so `node --test` runs it. None of it
 * ever holds a secret value: the screen reads names and origins, and the one value it knows is
 * the one in the password field until it is saved.
 */

/** The origin of a secret as the table words it, and the pill that draws it. */
const SOURCES = {
  file: { label: "secrets.env", pill: "ok" },
  env: { label: "ambiente", pill: "info" },
  missing: { label: "ausente", pill: "bad" },
};

/** @param {string} source */
export function sourceOf(source) {
  return SOURCES[source] ?? SOURCES.missing;
}

/**
 * What the action column offers for a row: change the value in `secrets.env`, set one that is
 * missing, or only say that the environment has it (agsync never writes over the environment).
 * @param {import("./ipc.js").SecretRow} row
 * @returns {{ kind: "replace" | "define" | "info", label: string }}
 */
export function actionOf(row) {
  if (row.source === "env") {
    return { kind: "info", label: "Vem do ambiente; o agsync só informa." };
  }
  return row.source === "file" ? { kind: "replace", label: "Trocar valor" } : { kind: "define", label: "Definir" };
}

/** "mcp context7, mcp github", or a dash when nothing known asks for it. @param {import("./ipc.js").SecretRow} row */
export function usedBy(row) {
  return row.used_by.length > 0 ? row.used_by.join(", ") : "—";
}

/** The name the core accepts: letters, digits and `_`, not starting with a digit. @param {string} name @returns {string} the error, or "" */
export function nameError(name) {
  return /^[A-Za-z_][A-Za-z0-9_]*$/.test(name) ? "" : "Use só letras, números e _.";
}

/** An empty value is not saved. @param {string} value @returns {string} the error, or "" */
export function valueError(value) {
  return value === "" ? "Informe o valor." : "";
}

/**
 * Whether saving `name` replaces a value `secrets.env` already has, so the user is asked first.
 * `confirmed` is the name the user already agreed to replace.
 * @param {import("./ipc.js").SecretRow[]} rows
 * @param {string} name
 * @param {string} confirmed
 */
export function needsConfirmation(rows, name, confirmed) {
  return confirmed !== name && rows.some((row) => row.name === name && row.in_file);
}

/** What the screen says once saved. @param {string} name */
export function savedText(name) {
  return `Segredo ${name} gravado. O valor não é mostrado de novo.`;
}

/** The question of the dialog before replacing. @param {string} name */
export function replaceTitle(name) {
  return `Trocar o valor de ${name}?`;
}

/**
 * What the form does with its two fields, which are anything with a `value` and a `focus()`, so
 * it runs without a page. The rule it keeps: the Valor field never holds a value typed for another
 * secret, and nothing is left in it when the user goes away.
 * @param {{ name: Field, value: Field, reset: () => void }} parts `reset` clears the messages of the form
 * @typedef {{ value: string, focus: () => void }} Field
 */
export function createForm({ name, value, reset }) {
  /** The name the user already agreed to replace, so saving it does not ask again. */
  let confirmed = "";
  return {
    /**
     * Puts a name in the form with an empty value, and focuses "Nome" to define it, or "Valor"
     * when the user already agreed to replace it.
     * @param {string} secret
     * @param {{ replacing?: boolean }} [options]
     */
    define(secret, { replacing = false } = {}) {
      reset();
      name.value = secret;
      value.value = "";
      confirmed = replacing ? secret : "";
      (replacing ? value : name).focus();
    },
    /** The user left the screen: no value stays in the field. */
    leave() {
      value.value = "";
      confirmed = "";
    },
    /** The name the user agreed to replace, or "". */
    get confirmed() {
      return confirmed;
    },
    /** The user agreed to replace `secret` (or, with "", to nothing). @param {string} secret */
    agree(secret) {
      confirmed = secret;
    },
  };
}

export const REPLACE_TEXT = "O valor atual em secrets.env será sobrescrito e não dá para recuperar.";
