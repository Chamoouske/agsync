/**
 * What the status panel shows, worked out from the data of the `panel` command. No DOM here,
 * so `node --test` runs it. Times are passed in (`now`) so they can be tested.
 */
import { changes, plural, shortSha } from "./plan.js";

/** @typedef {import("./ipc.js").PanelView} PanelView */
/** @typedef {import("./ipc.js").PanelItem} PanelItem */

const MINUTE = 60_000;
const HOUR = 60 * MINUTE;
const DAY = 24 * HOUR;

/** "1 min", "3 h", "2 dias": a span of time, rounded down to its largest unit. @param {number} ms */
export function span(ms) {
  if (ms < MINUTE) {
    return "menos de 1 min";
  }
  if (ms < HOUR) {
    return `${Math.floor(ms / MINUTE)} min`;
  }
  if (ms < DAY) {
    return `${Math.floor(ms / HOUR)} h`;
  }
  return plural(Math.floor(ms / DAY), "dia", "dias");
}

/** "Última verificação" with its value: "há 2 h", or "nunca" without a line in check.log. @param {string | null | undefined} iso @param {number} now */
export function lastCheck(iso, now) {
  return ago(iso, now) ?? "nunca";
}

/**
 * "há 2 h" for a UTC time, or "agora há pouco" under a minute (a clock a little ahead counts
 * as that too). `null` for no time.
 * @param {string | null | undefined} iso
 * @param {number} now milliseconds since the epoch
 */
export function ago(iso, now) {
  const at = iso ? Date.parse(iso) : NaN;
  if (Number.isNaN(at)) {
    return null;
  }
  const diff = now - at;
  return diff < MINUTE ? "agora há pouco" : `há ${span(diff)}`;
}

/**
 * When the next check is due: the last one plus the interval of `machine.toml`. The scheduler
 * is not asked, so a check that is long overdue says the scheduler may not be running.
 * @param {string | null | undefined} checked UTC time of the last check
 * @param {number} intervalMinutes
 * @param {number} now
 * @returns {{ text: string, late: boolean } | null}
 */
export function nextCheck(checked, intervalMinutes, now) {
  const last = checked ? Date.parse(checked) : NaN;
  if (Number.isNaN(last)) {
    return null;
  }
  const due = last + intervalMinutes * MINUTE;
  if (due > now) {
    return { text: `daqui a ${span(due - now)}`, late: false };
  }
  const overdue = now - due;
  const long = overdue > intervalMinutes * 2 * MINUTE;
  return {
    text: long
      ? `previsto há ${span(overdue)}; o agendador pode não estar ativo (agsync schedule install)`
      : `previsto há ${span(overdue)}`,
    late: true,
  };
}

/** "15:42", in the time zone of the machine. @param {Date} date */
export function clock(date) {
  return date.toLocaleTimeString("pt-BR", { hour: "2-digit", minute: "2-digit" });
}

/** "29/11/2026 15:36", in the time zone of the machine. @param {string | null | undefined} iso */
export function stamp(iso) {
  const at = iso ? Date.parse(iso) : NaN;
  if (Number.isNaN(at)) {
    return null;
  }
  return new Date(at).toLocaleString("pt-BR", { dateStyle: "short", timeStyle: "short" }).replace(",", "");
}

/** "aplicado em 29/11/2026 15:36": when the last apply wrote state.json, not the commit date. @param {string | null | undefined} iso */
export function appliedStamp(iso) {
  const at = stamp(iso);
  return at ? `aplicado em ${at}` : null;
}

/** The agsync.yaml of the pending commit does not validate. @param {PanelView} data */
export function invalid(data) {
  return data.pending?.kind === "invalid" ? data.pending : null;
}

/**
 * The pill of the repo panel: what is the matter with this machine, most serious first. `null`
 * when no check has read the repo: the banner and "Última verificação: nunca" already say it.
 * @param {PanelView} data
 * @returns {{ kind: "ok" | "warn" | "bad" | "info", label: string } | null}
 */
export function situation(data) {
  if (invalid(data)) {
    return { kind: "bad", label: "agsync.yaml inválido" };
  }
  if (data.changes > 0) {
    return { kind: "warn", label: plural(data.changes, "mudança pendente", "mudanças pendentes") };
  }
  if (data.repo && data.repo.applied === null) {
    return { kind: "info", label: "nunca aplicado" };
  }
  if (data.repo && !data.repo.checked_at) {
    return null;
  }
  return { kind: "ok", label: "em dia" };
}

/** What each situation of an item looks like in the table. */
const ITEM_STATUS = {
  up_to_date: { kind: "ok", label: "em dia" },
  new: { kind: "info", label: "novo" },
  changed: { kind: "warn", label: "mudou no repo" },
  removed: { kind: "warn", label: "sai do repo" },
  manual: { kind: "warn", label: "manual com mesmo nome" },
  skipped: { kind: "info", label: "pulado" },
};

/** @param {PanelItem} item */
export function itemStatus(item) {
  return ITEM_STATUS[item.status] ?? ITEM_STATUS.up_to_date;
}

/**
 * The three counters, each with where it leads: pending and manual to the review; skipped has
 * no screen yet (Saúde e segredos, PER-50), so it leads nowhere.
 * @param {PanelView} data
 */
export function counters(data) {
  const skipped = data.items.filter((i) => i.status === "skipped").length;
  return [
    { id: "pendentes", count: data.changes, label: data.changes === 1 ? "pendente" : "pendentes", to: "#revisao" },
    { id: "manuais", count: data.manual, label: data.manual === 1 ? "manual" : "manuais", to: "#revisao" },
    { id: "pulados", count: skipped, label: skipped === 1 ? "pulado" : "pulados", to: null },
  ];
}

/**
 * Whether Revisar can be pressed, and if not, why: the reason is shown beside the button and tied
 * to it with `aria-describedby`, so it is not only a dimmed button.
 * @param {PanelView} data
 * @returns {{ enabled: boolean, label: string, reason: string }}
 */
export function review(data) {
  if (invalid(data)) {
    return { enabled: false, label: "Revisar", reason: "agsync.yaml inválido" };
  }
  if (data.changes === 0 && data.repo && !data.repo.checked_at) {
    return { enabled: false, label: "Revisar", reason: "Use Verificar agora primeiro" };
  }
  if (data.changes === 0) {
    return { enabled: false, label: "Revisar", reason: "Nada a revisar" };
  }
  return { enabled: true, label: `Revisar ${changes(data.changes)}`, reason: "" };
}

/** No check has ever read the repo: nothing is known to be pending, and nothing is known to be up to date. @param {PanelView} data */
export function unchecked(data) {
  return Boolean(data.repo) && !data.repo.checked_at && data.changes === 0 && !invalid(data);
}

/**
 * Lines of the pending banner that deserve a second look: third-party builds and manual
 * installs.
 * @param {PanelView} data
 * @returns {{ kind: "bad" | "warn", text: string }[]}
 */
export function alerts(data) {
  const out = [];
  const builds = data.pending?.kind === "changes" ? data.pending.builds : [];
  if (builds.length > 0) {
    const names = builds.map((b) => b.name).join(", ");
    out.push({ kind: "bad", text: `${plural(builds.length, "build executa", "builds executam")} código de terceiros nesta máquina: ${names}.` });
  }
  if (data.manual > 0) {
    out.push({
      kind: "warn",
      text: `${plural(data.manual, "instalação manual tem", "instalações manuais têm")} o mesmo nome de um item do agsync.yaml e ${data.manual === 1 ? "fica" : "ficam"} como ${data.manual === 1 ? "está" : "estão"} (a revisão permite adotar).`,
    });
  }
  return out;
}

/** The commit the pending news is about, short. @param {PanelView} data */
export function remoteCommit(data) {
  return data.repo?.remote ? shortSha(data.repo.remote) : null;
}

/**
 * What a finished check says. The core words its result for the terminal ("rode agsync apply");
 * here it only matters whether the repo could be reached. When it could not, the core's own text
 * is the problem to show; otherwise the panel already shows what the check found.
 * @param {{ outcome: "busy" } | { outcome: "done", text: string }} outcome
 * @returns {{ note: string, problem: string | null }}
 */
export function describeCheck(outcome) {
  if (outcome.outcome === "busy") {
    return { note: "Outro agsync (um check ou um apply) está rodando: nada foi feito. Tente de novo em instantes.", problem: null };
  }
  const unreachable = /^(remoto inacessivel|snapshot de )/.test(outcome.text);
  return unreachable ? { note: "", problem: outcome.text } : { note: "Verificação concluída.", problem: null };
}
