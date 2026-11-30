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

/** What each fix of a check is called on its button. */
const FIXES = { schedule: "Reinstalar agendamento" };

/** @param {string | undefined} fix @returns {string | null} */
export function fixLabel(fix) {
  return (fix && FIXES[fix]) || null;
}

/**
 * The line over the list: how many problems, or that nothing is wrong. A doctor that stopped
 * early did not look at everything, so it never says "Tudo certo".
 * @param {import("./ipc.js").DoctorReport} report
 * @returns {{ kind: "ok" | "warn" | "bad", text: string }}
 */
export function summary(report) {
  const problems = report.checks.filter((c) => c.level === "problem").length;
  const warns = report.checks.filter((c) => c.level === "warn").length;
  if (problems > 0) {
    return { kind: "bad", text: `${plural(problems, "problema", "problemas")}${warns > 0 ? ` e ${plural(warns, "aviso", "avisos")}` : ""}` };
  }
  if (!report.complete) {
    return { kind: "warn", text: "O diagnóstico parou antes do fim" };
  }
  return warns > 0 ? { kind: "warn", text: plural(warns, "aviso", "avisos") } : { kind: "ok", text: "Tudo certo" };
}

/**
 * How the answer of "Reinstalar agendamento" reads: it registered, or it did not (a warning).
 * @param {import("./ipc.js").InitSchedule} scheduling
 * @returns {{ ok: boolean, title: string, detail: string }}
 */
export function reinstallSummary(scheduling) {
  if (scheduling.status === "scheduled") {
    return { ok: true, title: `Agendamento reinstalado: o check roda a cada ${scheduling.minutes} min.`, detail: "" };
  }
  return { ok: false, title: "Não foi possível reinstalar o agendamento. Rode agsync schedule install no terminal.", detail: scheduling.reason };
}
