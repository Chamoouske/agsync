/**
 * Unexpected failures of the window: an exception, a promise nobody caught, a screen that
 * could not be drawn. Each one is written to the app log and shown, the real output and the
 * next step, in the red banner of the shell, above the screen: the page is never left blank.
 *
 * Failures the screens expect (the plan could not be read, an item failed) are theirs to
 * show; they do not come here.
 */
import { banner, button, el } from "./dom.js";
import { invoke, logFailure } from "./ipc.js";

/** What to do next, in the words of the other error screens of the shell. */
export const NEXT_STEP =
  "Próximo passo: recarregue o app. Se continuar, abra o log e rode agsync status no terminal para ver a saída completa.";

/** Browsers report these for harmless layout work; they are not failures of the app. */
const NOISE = [/^ResizeObserver loop/];

/**
 * The text of what was thrown, as it is, and its stack when there is one.
 * @param {unknown} error an Error, a string, or whatever a promise was rejected with
 * @returns {{ output: string, stack: string }}
 */
export function describeFailure(error) {
  if (error instanceof Error) {
    return { output: error.message || error.name, stack: error.stack ?? "" };
  }
  if (typeof error === "string") {
    return { output: error, stack: "" };
  }
  try {
    return { output: JSON.stringify(error) ?? String(error), stack: "" };
  } catch {
    return { output: String(error), stack: "" };
  }
}

/** True for what is not worth showing. @param {string} output */
export function isNoise(output) {
  return output.trim() === "" || NOISE.some((pattern) => pattern.test(output));
}

/** The same failure twice is one banner counting. @param {string} source @param {string} output */
export function failureKey(source, output) {
  return `${source}\n${output}`;
}

/** "×3" after the title once the same failure came again; nothing for the first. @param {number} count */
export function repeated(count) {
  return count > 1 ? ` (×${count})` : "";
}

/** Failures already shown, by key, with how many times. */
const counts = new Map();
/** The banner on screen, if any. @type {HTMLElement | null} */
let current = null;
/** @type {HTMLElement | null} */
let host = null;

/**
 * Writes `error` to the log and shows it. Safe to call from anywhere, any number of times.
 * @param {string} source `erro`, `promessa` or `tela`
 * @param {unknown} error
 */
export function reportFailure(source, error) {
  const { output, stack } = describeFailure(error);
  if (isNoise(output)) {
    return;
  }
  const key = failureKey(source, output);
  const count = (counts.get(key) ?? 0) + 1;
  counts.set(key, count);
  if (count === 1) {
    logFailure(source, output, stack);
  }
  show(output, count);
}

/**
 * Where the banner goes: the element of the screen content. Called once, before anything runs.
 * @param {HTMLElement} main
 */
export function mount(main) {
  host = main;
}

/** Puts the banner back on top after a screen redraw replaced the content of the host. */
export function restore() {
  if (current && host && current.parentNode !== host) {
    host.prepend(current);
  }
}

function show(output, count) {
  if (!host) {
    return;
  }
  const note = el("p", { className: "muted", attrs: { role: "status" } });
  const actions = el("div", { className: "actions" },
    button("Recarregar", "btn pri", false, () => location.reload()),
    logButton(note),
    button("Fechar", "btn", false, dismiss));
  const box = banner("bad", `Algo inesperado aconteceu${repeated(count)}`, output, actions);
  box.setAttribute("role", "alert");
  box.querySelector(".grow")?.append(el("p", { className: "muted" }, NEXT_STEP), note);
  current?.remove();
  current = box;
  host.prepend(box);
}

function dismiss() {
  current?.remove();
  current = null;
}

/**
 * Opens the app log, and says where it is (or why it could not be opened) in `note`.
 * @param {HTMLElement} note
 */
export async function openLog(note) {
  try {
    note.textContent = `Log do app aberto: ${await invoke("open_logs")}`;
  } catch (error) {
    note.textContent = `Não consegui abrir o log: ${describeFailure(error).output}`;
  }
}

/** The "Abrir log" button of every error banner. @param {HTMLElement} note */
export function logButton(note) {
  return button("Abrir log", "btn", false, () => openLog(note));
}

/** Listens for what nobody caught. Call once, first thing. */
export function install() {
  window.addEventListener("error", (event) => {
    // A resource that failed to load has no `error`: boot.js watches for those.
    if (event.error || event.message) {
      reportFailure("erro", event.error ?? event.message);
    }
  });
  window.addEventListener("unhandledrejection", (event) => reportFailure("promessa", event.reason));
}
