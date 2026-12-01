/**
 * What the first-use assistant decides, with no DOM, so `node --test` runs it: the steps, the
 * profile chips, what is wrong with the form, and how the answer of the repo test reads.
 */
import { shortSha } from "./plan.js";

/** The five steps of `agsync init`, in order. */
export const STEPS = ["Repositório", "Acesso ao repo", "Agendamento", "Hook de shell", "Primeiro apply"];

/**
 * A profile name as `machine.toml` takes it: no blanks, no commas. `null` when nothing is left.
 * @param {string} text
 */
export function normalizeProfile(text) {
  const name = text.trim();
  return name === "" || /[\s,]/.test(name) ? null : name;
}

/**
 * The chips after typing `text`: one name, or several split by comma or blank, each added once.
 * @param {string[]} profiles
 * @param {string} text
 */
export function addProfiles(profiles, text) {
  const added = text.split(/[\s,]+/).map(normalizeProfile).filter((name) => name !== null);
  return [...new Set([...profiles, ...added])];
}

/**
 * What stops the repo test: the url and at least one profile are needed, the ref has no blanks.
 * @param {{ url: string, ref: string, profiles: string[] }} form
 * @returns {{ url?: string, ref?: string, profiles?: string }}
 */
export function formErrors(form) {
  const errors = {};
  if (form.url.trim() === "") {
    errors.url = "Informe a URL do repo.";
  }
  if (/\s/.test(form.ref.trim())) {
    errors.ref = "A ref não pode ter espaços.";
  }
  if (form.profiles.length === 0) {
    errors.profiles = "Escolha ao menos um perfil.";
  }
  return errors;
}

/** The ref to send: `null` for the default one (`main`) when the field is empty. @param {string} ref */
export function wantedRef(ref) {
  const text = ref.trim();
  return text === "" ? null : text;
}

/**
 * How the answer of the repo test reads on screen.
 * @param {import("./ipc.js").InitProbe} probe
 * @param {string[]} chosen the profiles of the form
 * @returns {{ reachable: boolean, commit: string | null, hint: string | null, reason: string | null,
 *   yaml: "valid" | "invalid" | null, yamlError: string | null, repoProfiles: string[], unknown: string[] }}
 */
export function probeSummary(probe, chosen) {
  const base = { reachable: false, commit: null, hint: null, reason: null, yaml: null, yamlError: null, repoProfiles: [], unknown: [] };
  if (probe.access.status === "unreachable") {
    return { ...base, reason: probe.access.reason, hint: probe.access.hint };
  }
  const summary = { ...base, reachable: true, commit: shortSha(probe.access.commit) };
  if (probe.yaml?.status === "valid") {
    const repoProfiles = probe.yaml.profiles;
    // A repo that declares no profiles takes any; one that does declare them only those.
    const unknown = repoProfiles.length === 0 ? [] : chosen.filter((name) => !repoProfiles.includes(name));
    return { ...summary, yaml: "valid", repoProfiles, unknown };
  }
  return { ...summary, yaml: "invalid", yamlError: probe.yaml?.reason ?? "agsync.yaml não foi lido." };
}

/**
 * The line under the title of step 3: what registers the check on this OS.
 * @param {string} userAgent
 */
export function schedulerNote(userAgent) {
  return /Windows/i.test(userAgent)
    ? "Tarefa do seu usuário no Agendador de Tarefas, sem admin."
    : "Timer de usuário do systemd ou, sem ele, uma linha no cron.";
}

/**
 * How the answer of `init_schedule` reads.
 * @param {import("./ipc.js").InitSchedule} answer
 * @returns {{ ok: boolean, title: string, detail: string }}
 */
export function scheduleSummary(answer) {
  if (answer.status === "scheduled") {
    return { ok: true, title: `Check agendado a cada ${answer.minutes} min.`, detail: answer.notes.join("\n") };
  }
  return { ok: false, title: "Não foi possível agendar o check. Rode agsync init no terminal para tentar de novo.", detail: answer.reason };
}

/**
 * One line per shell of the answer of `init_hook`; a failure is a warning that lets the
 * assistant go on.
 * @param {import("./ipc.js").InitHooked[]} results
 * @returns {{ ok: boolean, text: string }[]}
 */
export function hookSummary(results) {
  return results.map((r) => {
    switch (r.outcome) {
      case "installed":
        return { ok: true, text: `${r.shell}: hook instalado em ${r.profile}` };
      case "already_there":
        return { ok: true, text: `${r.shell}: o hook já estava em ${r.profile}` };
      case "declined":
        return { ok: true, text: `${r.shell}: não instalado, como pedido` };
      case "no_profile":
        return { ok: false, text: `${r.shell}: perfil não encontrado; hook não instalado` };
      default:
        return { ok: false, text: `${r.shell}: hook não instalado: ${r.reason}` };
    }
  });
}

/**
 * What the last step offers: the review of the first apply, or the Painel when there is nothing
 * to review: the repo was not read, or its agsync.yaml does not validate.
 * @param {"valid" | "invalid" | null} yaml what the test of step 2 found; `null`: the repo was not read
 */
export function lastStep(yaml) {
  if (yaml === "valid") {
    return { text: "Revise o que será instalado e aplique.", review: true };
  }
  const why = yaml === "invalid" ? "o agsync.yaml não valida. Corrija no repo e use Verificar agora no painel" : "o repo não foi lido. Use Verificar agora no painel quando houver acesso";
  return { text: `Primeiro apply pulado: ${why}.`, review: false };
}
