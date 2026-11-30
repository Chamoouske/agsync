/**
 * @typedef {object} Screen
 * @property {string} id
 * @property {string} label
 * @property {string} group
 * @property {string} summary
 */

/** @type {Screen[]} */
export const screens = [
  { id: "init", label: "Primeiro uso", group: "Configurar", summary: "Equivale ao agsync init." },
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
 * Screen for a location hash, falling back to the first one when unknown.
 * @param {string} hash
 * @param {Screen[]} list
 * @returns {Screen}
 */
export function screenFor(hash, list) {
  const id = hash.replace(/^#/, "");
  return list.find((s) => s.id === id) ?? list.find((s) => s.id === "painel");
}
