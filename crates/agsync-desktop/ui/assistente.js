/**
 * What the first-use assistant decides, with no DOM, so `node --test` runs it: the steps, the
 * profile chips, what is wrong with the form, and how the answer of the repo test reads.
 */
import { shortSha } from "./plan.js";

/** The five steps of `agsync init`, in order. */
export const STEPS = ["Repositório", "Acesso ao repo", "Agendamento", "Hook de shell", "Primeiro apply"];

/** The steps this screen has today: the others come with the next PR of the issue. */
export const BUILT_STEPS = 2;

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
    errors.profiles = "Informe ao menos um perfil.";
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
