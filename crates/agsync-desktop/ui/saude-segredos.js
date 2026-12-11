/**
 * "Saúde e segredos", the secrets half: the names of this machine's secrets with their origin
 * and who uses them, and a form to set one (`agsync secret set`). The table comes from local files
 * only, so it loads when the screen opens.
 *
 * A value is never shown: the table has none, the password field is cleared the moment it is saved,
 * and nothing keeps it between the field and the command. The form is built once and never redrawn,
 * so what the user typed survives the table being read again.
 */
import { banner, button, el, pill } from "./dom.js";
import { logButton, reportFailure } from "./erro.js";
import { invoke } from "./ipc.js";
import { REPLACE_TEXT, actionOf, createForm, needsConfirmation, nameError, replaceTitle, savedText, sourceOf, usedBy, valueError } from "./segredos.js";

const view = {
  /** loading → ready | error */
  state: "loading",
  /** @type {import("./ipc.js").SecretsTable | null} */
  table: null,
  error: "",
};

let saving = false;

const tableRoot = el("div", { className: "stack" });
const HELP = "segredo-ajuda";
const nameInput = el("input", { id: "segredo-nome", type: "text", name: "segredo-nome", autocomplete: "off", spellcheck: false, attrs: { "aria-describedby": HELP } });
const valueInput = el("input", { id: "segredo-valor", type: "password", name: "segredo-valor", autocomplete: "off", attrs: { "aria-describedby": HELP } });
const nameSlot = el("p", { className: "alert-bad", id: "segredo-nome-erro", hidden: true, attrs: { role: "alert" } });
const valueSlot = el("p", { className: "alert-bad", id: "segredo-valor-erro", hidden: true, attrs: { role: "alert" } });
const saveButton = button("Gravar segredo", "btn pri", false, () => submit());
const formState = createForm({ name: nameInput, value: valueInput, reset: clearMessages });
const status = el("p", { className: "muted", attrs: { role: "status" } });
const failure = el("div", { className: "stack" });
const title = el("h2", { id: "titulo-segredo", textContent: "Definir segredo", tabIndex: -1 });

function message(error) {
  return error instanceof Error ? error.message : String(error);
}

/** The content of the half: the table and the form. Reads the table each time it is shown. */
export function mountSecrets() {
  load();
  return el("div", { className: "stack" }, tableRoot, form());
}

/** Reads the table, without clearing what is on screen when it is a second read. */
async function load() {
  if (view.table === null) {
    view.state = "loading";
    draw();
  }
  try {
    view.table = await invoke("secrets");
    view.state = "ready";
  } catch (error) {
    view.error = message(error);
    view.state = "error";
  }
  draw();
}

function draw() {
  const focused = tableRoot.contains(document.activeElement) ? document.activeElement.getAttribute("data-key") : "";
  try {
    tableRoot.replaceChildren(...content());
  } catch (error) {
    tableRoot.replaceChildren(el("p", { textContent: "Esta tela não pôde ser mostrada. Recarregue o app." }));
    reportFailure("tela", error);
  }
  if (focused) {
    tableRoot.querySelector(`[data-key="${focused}"]`)?.focus({ preventScroll: true });
  }
}

function content() {
  if (view.state === "loading") {
    return [el("div", { className: "banner info" },
      el("div", { className: "spin", attrs: { role: "status", "aria-label": "Carregando" } }),
      el("div", { className: "grow" }, el("div", { className: "t" }, "Lendo os segredos: secrets.env e o ambiente")))];
  }
  if (view.state === "error") {
    const logNote = el("p", { className: "muted", attrs: { role: "status" } });
    const box = banner("bad", "Não consegui ler os segredos", view.error,
      el("div", { className: "actions" }, logButton(logNote), button("Tentar de novo", "btn", false, load)));
    box.setAttribute("role", "alert");
    return [box, logNote];
  }
  return tablePanel(view.table);
}

/** @param {import("./ipc.js").SecretsTable} table */
function tablePanel(table) {
  const parts = [];
  if (table.rows.length === 0) {
    parts.push(el("div", { className: "empty" },
      el("h2", { textContent: "Nenhum segredo" }),
      el("p", {}, "Use ", el("code", {}, "${VAR}"), " no agsync.yaml para referenciar um valor. O agsync lê primeiro o ambiente e depois o secrets.env.")));
  } else {
    const head = el("tr", {}, ...["Nome", "Origem", "Usado por", "Ação"].map((t) => el("th", { scope: "col", textContent: t })));
    const rows = table.rows.map((row) => tableRow(row));
    parts.push(el("section", { className: "panel", attrs: { "aria-label": "Segredos" } },
      el("header", {}, el("h2", { textContent: "Segredos" })),
      el("table", { className: "items" }, el("thead", {}, head), el("tbody", {}, ...rows))));
  }
  parts.push(el("p", { className: "muted" }, "Arquivo: ", el("span", { className: "mono", textContent: table.file })));
  if (!table.references_read) {
    parts.push(el("p", { className: "muted", textContent: "O agsync.yaml aplicado não está nesta máquina: o \"Usado por\" fica vazio e os segredos que ele pede só aparecem no diagnóstico." }));
  }
  return parts;
}

/** @param {import("./ipc.js").SecretRow} row */
function tableRow(row) {
  const source = sourceOf(row.source);
  const action = actionOf(row);
  const cell = action.kind === "info"
    ? el("span", { className: "muted", textContent: action.label })
    : button(action.label, "btn", false, () => (action.kind === "replace" ? askReplace(row.name) : define(row.name)));
  if (action.kind !== "info") {
    cell.setAttribute("data-key", `acao-${row.name}`);
    cell.setAttribute("aria-label", `${action.label}: ${row.name}`);
  }
  return el("tr", {},
    el("td", { className: "mono", textContent: row.name }),
    el("td", {}, pill(source.pill, source.label)),
    el("td", { className: "mono", textContent: usedBy(row) }),
    el("td", {}, cell));
}

function form() {
  const nameField = el("div", { className: "field" }, el("label", { htmlFor: "segredo-nome", textContent: "Nome" }), nameInput, nameSlot);
  const valueField = el("div", { className: "field" }, el("label", { htmlFor: "segredo-valor", textContent: "Valor" }), valueInput, valueSlot);
  const body = el("form", { className: "body stack", noValidate: true, onsubmit: (event) => { event.preventDefault(); submit(); } },
    el("p", { className: "muted", id: HELP, textContent: "O valor vai para o secrets.env e não é mostrado de novo." }),
    nameField, valueField,
    el("div", { className: "actions" }, saveButton),
    status, failure);
  return el("section", { className: "panel", attrs: { "aria-label": "Definir segredo" } },
    el("header", {}, title), body);
}

/** Shows or clears the error under a field; the help of the form always describes it. */
function fieldError(input, slot, text) {
  slot.textContent = text;
  slot.hidden = text === "";
  if (text) {
    input.setAttribute("aria-invalid", "true");
    input.setAttribute("aria-describedby", `${HELP} ${slot.id}`);
  } else {
    input.removeAttribute("aria-invalid");
    input.setAttribute("aria-describedby", HELP);
  }
}

function clearMessages() {
  status.textContent = "";
  failure.replaceChildren();
  fieldError(nameInput, nameSlot, "");
  fieldError(valueInput, valueSlot, "");
}

/**
 * Puts a name in the form and focuses the field: "Nome" to define it (what asked for it is a
 * missing secret), or "Valor" when the user already agreed to replace it. Also what the
 * doctor's "Definir segredo" calls.
 * @param {string} name
 * @param {{ replacing?: boolean }} [options]
 */
export const define = formState.define;

/** The user went to another screen: the value typed is not left in the page. */
export function leaveSecrets() {
  formState.leave();
}

/** The user chose "Trocar valor": ask before the value is overwritten. @param {string} name */
function askReplace(name) {
  askBefore(name, () => define(name, { replacing: true }));
}

async function submit() {
  if (saving) {
    return;
  }
  clearMessages();
  const name = nameInput.value.trim();
  const errors = { name: nameError(name), value: valueError(valueInput.value) };
  fieldError(nameInput, nameSlot, errors.name);
  fieldError(valueInput, valueSlot, errors.value);
  if (errors.name || errors.value) {
    (errors.name ? nameInput : valueInput).focus();
    return;
  }
  if (needsConfirmation(view.table?.rows ?? [], name, formState.confirmed)) {
    askBefore(name, () => { formState.agree(name); submit(); });
    return;
  }
  await save(name);
}

/**
 * Writes the secret. The button is disabled meanwhile, so the keyboard that was on it waits on
 * the title of the form; a failure takes it to the error.
 */
async function save(name) {
  saving = true;
  if (document.activeElement === saveButton) {
    title.focus({ preventScroll: true });
  }
  saveButton.disabled = true;
  try {
    await invoke("secret_set", { name, value: valueInput.value });
    // Gone from the field as soon as it is saved; the table is read again for the new origin.
    valueInput.value = "";
    formState.agree("");
    status.textContent = savedText(name);
    await load();
    nameInput.focus();
  } catch (error) {
    const box = banner("bad", "Não consegui gravar o segredo", message(error));
    box.id = "erro-segredo";
    box.tabIndex = -1;
    box.setAttribute("role", "alert");
    failure.replaceChildren(box);
    box.focus({ preventScroll: true });
  } finally {
    saving = false;
    saveButton.disabled = false;
  }
}

/** The dialog before a value is overwritten. "Cancelar" has the focus, and Esc cancels. */
function askBefore(name, go) {
  const cancel = button("Cancelar", "btn", false, () => dialog.close("cancel"));
  const replace = button("Trocar valor", "btn pri", false, () => {
    dialog.close("replace");
    go();
  });
  const dialog = el("dialog", { className: "dlg", attrs: { "aria-labelledby": "dlg-title", "aria-describedby": "dlg-text" } },
    el("h2", { id: "dlg-title", textContent: replaceTitle(name) }),
    el("div", { id: "dlg-text", className: "stack" }, el("p", {}, REPLACE_TEXT)),
    el("div", { className: "actions" }, cancel, replace));
  dialog.addEventListener("close", () => dialog.remove());
  document.body.append(dialog);
  dialog.showModal();
  cancel.focus();
}
