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
  const unchecked = scheduleChecked ? "" : " O agendamento não foi verificado aqui.";
  if (problems > 0) {
    const andWarns = warns > 0 ? `, ${plural(warns, "aviso", "avisos")}` : "";
    return { kind: "bad", text: `${plural(problems, "problema", "problemas")}${andWarns}.${unchecked}` };
  }
  if (!report.complete) {
    return { kind: "warn", text: `O diagnóstico parou antes do fim.${unchecked}` };
  }
  if (warns > 0) {
    return { kind: "warn", text: `${plural(warns, "aviso", "avisos")}.${unchecked}` };
  }
  return { kind: scheduleChecked ? "ok" : "info", text: `Nenhum problema.${unchecked}` };
}

/** Where the whole output of a failed reinstall is: the screen shows only what it means. */
const SEE_LOG = "a saída completa ficou no log do app (Abrir log).";
const IN_TERMINAL = `Próximo passo: rode agsync schedule install no terminal; ${SEE_LOG}`;

/**
 * What a failed reinstall means, by what its output says, first match wins: the CLI the
 * schedule runs is missing, the interval is 0, the app gave up waiting, there is no scheduler,
 * the system said no, the scheduler failed. Anything else is the last line.
 */
const FAILURES = [
  { when: /a cli agsync n[aã]o est[aá] ao lado|appimage/i, title: "A CLI agsync não está ao lado do app, e é ela que o agendamento roda.", next: `Próximo passo: instale a CLI agsync e rode agsync init no terminal; ${SEE_LOG}` },
  { when: /check_interval_minutes = 0 em /, title: "O intervalo do check em machine.toml é 0.", next: `Próximo passo: ponha um check_interval_minutes maior que 0 em machine.toml e use Reinstalar agendamento de novo; ${SEE_LOG}` },
  { when: /n[aã]o respondeu em/i, title: "A reinstalação do agendamento não respondeu a tempo.", next: `Próximo passo: use Rodar diagnóstico para ver se o agendamento ficou registrado; ${SEE_LOG}` },
  { when: /sem `systemctl --user` funcional/, title: "Esta máquina não tem agendador para o check (nem systemd de usuário nem crontab).", next: `Próximo passo: o agsync hook roda o check quando o shell abre; instale-o com agsync init no terminal; ${SEE_LOG}` },
  { when: /acesso negado|access is denied|permission denied|permiss[aã]o/i, title: "O sistema negou permissão para registrar o agendamento.", next: IN_TERMINAL },
  { when: /schtasks|systemctl|crontab|launchctl/i, title: "O agendador do sistema recusou o registro do agendamento.", next: IN_TERMINAL },
  { when: /(?:)/, title: "O sistema não deixou registrar o agendamento.", next: IN_TERMINAL },
];

/**
 * How the answer of "Reinstalar agendamento" reads: it registered, or it did not (a warning in
 * one sentence and the next step; the output itself goes to the app log, not to the screen).
 * @param {import("./ipc.js").InitSchedule} scheduling
 * @returns {{ ok: boolean, title: string, next: string }}
 */
export function reinstallSummary(scheduling) {
  if (scheduling.status === "scheduled") {
    return { ok: true, title: "Agendamento reinstalado. Diagnóstico atualizado.", next: "" };
  }
  const { title, next } = FAILURES.find((f) => f.when.test(scheduling.reason));
  return { ok: false, title, next };
}
