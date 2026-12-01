/**
 * What the Histórico screen shows, worked out from the data of the `history` command. No DOM
 * here, so `node --test` runs it.
 */
import { plural, shortSha } from "./plan.js";
import { stamp } from "./estado.js";

/** @typedef {import("./ipc.js").HistoryView} HistoryView */

/** The words of each level of a check.log line, and the pill that draws it. */
const LEVELS = {
  info: { label: "info", pill: "info" },
  pending: { label: "pendência", pill: "warn" },
  error: { label: "erro", pill: "bad" },
};

/** @param {string} level */
export function checkLevel(level) {
  return Object.hasOwn(LEVELS, level) ? LEVELS[level] : LEVELS.info;
}

/** "12 itens em 3 agentes". @param {number} items @param {number} agents */
export function itemsText(items, agents) {
  if (items === 0) {
    return "nenhum item escrito";
  }
  return `${plural(items, "item", "itens")} em ${plural(agents, "agente", "agentes")}`;
}

/** The git date of a commit, or that the snapshot cache does not have it. @param {string | null} iso */
export function commitDate(iso) {
  return stamp(iso) ?? "data desconhecida";
}

/** The previous commit is the current one: the last apply had failures (PER-81). @param {HistoryView} data */
export function partial(data) {
  return Boolean(data.current && data.previous && data.current.sha === data.previous.sha);
}

/**
 * Whether "Voltar para o anterior" can run, and why not. The screen never applies: the button
 * opens the review of the previous commit.
 * @param {HistoryView} data
 * @param {boolean} wired the review knows how to show a rollback
 * @returns {{ enabled: boolean, label: string, reason: string }}
 */
export function rollback(data, wired) {
  const label = data.previous ? `Voltar para ${shortSha(data.previous.sha)}` : "Voltar para o anterior";
  if (!data.previous) {
    return { enabled: false, label, reason: "Sem commit anterior: o rollback precisa de dois applies de commits diferentes." };
  }
  if (!wired) {
    return { enabled: false, label, reason: "Voltar pelo app ainda não está disponível. Por enquanto, rode agsync rollback no terminal." };
  }
  return { enabled: true, label, reason: "" };
}

/** Who a backup belongs to: the agent, the shell, or nobody in particular. @param {{ agent: string | null, file: string }} backup */
export function backupOwner(backup) {
  if (backup.agent) {
    return backup.agent;
  }
  return backup.file.startsWith("perfil do ") ? "shell" : "—";
}

/** "Mostrando 50 de 73 backups." when the list was cut. @param {HistoryView} data */
export function backupsNote(data) {
  if (data.backups_total <= data.backups.length) {
    return "";
  }
  return `Mostrando os ${data.backups.length} mais recentes de ${plural(data.backups_total, "backup", "backups")}. Os outros estão na pasta.`;
}
