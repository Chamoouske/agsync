/**
 * What the Saúde screen shows of the doctor, with no DOM so `node --test` runs it: the pill of
 * each check, the summary line and what the "Reinstalar agendamento" answer says.
 */
import { plural } from "./plan.js";

/** The words of the CLI for each level of a check, and the pill that draws it. */
const LEVELS = {
  ok: { label: "ok", pill: "ok" },
  info: { label: "info", pill: "info" },
  warn: { label: "aviso", pill: "warn" },
  problem: { label: "problema", pill: "bad" },
};

/** @param {string} level */
export function levelOf(level) {
  return LEVELS[level] ?? LEVELS.info;
}

/**
 * What the app can do about a check: reinstall the schedule, or set the secret it names. The
 * JSON of the core has `"schedule"` or `{ "secret": "NAME" }`.
 * @param {import("./ipc.js").DoctorFix | undefined} fix
 * @returns {{ kind: "schedule" } | { kind: "secret", name: string } | null}
 */
export function fixOf(fix) {
  if (fix === "schedule") {
    return { kind: "schedule" };
  }
  return typeof fix === "object" && fix?.secret ? { kind: "secret", name: fix.secret } : null;
}

/** The text of the button of a fix, or `null` when the check has none. @param {import("./ipc.js").DoctorFix | undefined} fix */
export function fixLabel(fix) {
  const found = fixOf(fix);
  if (!found) {
    return null;
  }
  return found.kind === "schedule" ? "Reinstalar agendamento" : "Definir segredo";
}

/**
 * The line over the list: how many problems, or that nothing is wrong. A doctor that stopped
 * early did not look at everything, so it never says "Nenhum problema". Without a CLI to judge the
 * schedule against (`scheduleChecked` false) it says so too, and is not green.
 * @param {import("./ipc.js").DoctorReport} report
 * @param {boolean} [scheduleChecked]
 * @returns {{ kind: "ok" | "info" | "warn" | "bad", text: string }}
 */
export function summary(report, scheduleChecked = true) {
  const problems = report.checks.filter((c) => c.level === "problem").length;
  const warns = report.checks.filter((c) => c.level === "warn").length;
  if (problems > 0) {
    return { kind: "bad", text: `${plural(problems, "problema", "problemas")}${warns > 0 ? `, ${plural(warns, "aviso", "avisos")}` : ""}.` };
  }
  if (!report.complete) {
    return { kind: "warn", text: "O diagnóstico parou antes do fim." };
  }
  const unchecked = scheduleChecked ? "" : " O agendamento não foi verificado aqui.";
  if (warns > 0) {
    return { kind: "warn", text: `${plural(warns, "aviso", "avisos")}.${unchecked}` };
  }
  return { kind: scheduleChecked ? "ok" : "info", text: `Nenhum problema.${unchecked}` };
}

/**
 * How the answer of "Reinstalar agendamento" reads: it registered, or it did not (a warning).
 * @param {import("./ipc.js").InitSchedule} scheduling
 * @returns {{ ok: boolean, title: string, detail: string }}
 */
export function reinstallSummary(scheduling) {
  if (scheduling.status === "scheduled") {
    return { ok: true, title: `Agendamento reinstalado. Diagnóstico atualizado.`, detail: "" };
  }
  return { ok: false, title: "Não foi possível reinstalar o agendamento. Rode agsync schedule install no terminal.", detail: scheduling.reason };
}
