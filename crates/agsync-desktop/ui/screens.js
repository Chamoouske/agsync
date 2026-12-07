/**
 * @typedef {object} Screen
 * @property {string} id
 * @property {string} label
 * @property {string} group
 * @property {string} summary
 * @property {(context: ScreenContext) => boolean} [visible] absent: always shown
 */

/**
 * What the navigation knows about the machine. `configured` is `null` until the first read.
 * @typedef {object} ScreenContext
 * @property {boolean | null} configured there is a machine.toml
 * @property {boolean} [wizard] the first-use assistant is running: its screen stays until it ends
 */

/** @type {Screen[]} */
export const screens = [
  { id: "init", label: "Primeiro uso", group: "Configurar", summary: "Equivale ao agsync init.", visible: (context) => context.configured === false || context.wizard === true },
  { id: "painel", label: "Painel", group: "Máquina", summary: "O que está aplicado nesta máquina e o que mudou no repo." },
  { id: "revisao", label: "Revisão e aplicação", group: "Máquina", summary: "Equivale ao agsync diff e agsync apply." },
  { id: "historico", label: "Histórico e rollback", group: "Máquina", summary: "Commit aplicado, o anterior e os backups." },
  { id: "saude", label: "Saúde e segredos", group: "Máquina", summary: "Equivale ao agsync doctor e agsync secret." },
  { id: "bandeja", label: "Bandeja", group: "Sistema", summary: "Ícone na área de notificação e o menu dele." },
];

export const devScreens = [
  { id: "padrao", label: "Padrão visual", group: "Para o dev", summary: "Tokens, tipografia e componentes base." },
];

/**
 * The screens the navigation shows now: "Primeiro uso" only while the machine has no machine.toml.
 * @param {Screen[]} list
 * @param {ScreenContext} context
 */
export function visibleScreens(list, context) {
  return list.filter((s) => s.visible?.(context) ?? true);
}

/**
 * Screen for a location hash, falling back to the panel when unknown. What follows a `/` is a
 * step inside the screen (`#bandeja/atualizar`), read by the screen itself.
 * @param {string} hash
 * @param {Screen[]} list
 * @returns {Screen}
 */
export function screenFor(hash, list) {
  const id = hash.replace(/^#/, "").split("/")[0];
  return list.find((s) => s.id === id) ?? list.find((s) => s.id === "painel");
}
