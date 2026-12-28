/**
 * What the review screen shows, worked out from the plan data. No DOM here, so
 * `node --test` runs it.
 */

/** @typedef {import("./ipc.js").ChangeView} ChangeView */
/** @typedef {import("./ipc.js").StatusView} StatusView */
/** @typedef {import("./ipc.js").Applied} Applied */
/** @typedef {import("./ipc.js").ApplyEvent} ApplyEvent */

/**
 * Sign, kind of change (for the colour) and wording of each action. The terms are the
 * CLI's: adotar is `--adopt`.
 */
export const OPS = {
  add: { sign: "+", kind: "add", label: "adicionar", done: "adicionado" },
  update: { sign: "~", kind: "alt", label: "atualizar", done: "atualizado" },
  overwrite: { sign: "~", kind: "alt", label: "sobrescrever (desvio manual, com backup)", done: "sobrescrito" },
  secret_changed: { sign: "~", kind: "alt", label: "secret alterado, reaplicar", done: "reaplicado" },
  adopt: { sign: "~", kind: "alt", label: "adotar a instalação manual", done: "adotado" },
  conflict: { sign: "=", kind: "keep", label: "fica como está (instalação manual de mesmo nome)", done: "mantido" },
  remove: { sign: "−", kind: "del", label: "remover (saiu do agsync.yaml)", done: "removido" },
  forget: { sign: "−", kind: "del", label: "esquecer (já removido fora do agsync)", done: "esquecido" },
  keep: { sign: "=", kind: "keep", label: "sem mudança", done: "sem mudança" },
};

/** @param {string} action */
export function op(action) {
  return OPS[action] ?? OPS.keep;
}

/** Seven characters of a commit, as git shows it. @param {string | null} sha */
export function shortSha(sha) {
  return sha ? sha.slice(0, 7) : "";
}

/**
 * Changes apply would write: everything but conflicts, which it leaves alone.
 * @param {StatusView} plan
 */
export function countChanges(plan) {
  return plan.agents.flatMap((a) => a.changes).filter((c) => c.action !== "conflict").length;
}

/** Nothing to build or write: the "Nada a mudar" screen. @param {StatusView} plan */
export function isEmpty(plan) {
  return countChanges(plan) === 0 && plan.builds.length === 0;
}

/**
 * Manual installs of the same name, with the agent that has them.
 * @param {StatusView} plan
 * @returns {{ agent: string, change: ChangeView }[]}
 */
export function conflicts(plan) {
  return plan.agents.flatMap((a) => a.changes.filter((c) => c.action === "conflict").map((change) => ({ agent: a.agent, change })));
}

/** The adopt checkbox has something to decide: a conflict now, or an adoption already chosen. @param {StatusView} plan */
export function canAdopt(plan) {
  return plan.agents.some((a) => a.changes.some((c) => c.action === "conflict" || c.action === "adopt"));
}

/** Agents that have something to show. @param {StatusView} plan */
export function agentsWithChanges(plan) {
  return plan.agents.filter((a) => a.changes.length > 0);
}

/**
 * "agent: reason" as the core words it.
 * @param {string} line
 * @returns {{ who: string, reason: string }}
 */
export function splitSkipped(line) {
  const at = line.indexOf(": ");
  return at < 0 ? { who: "", reason: line } : { who: line.slice(0, at), reason: line.slice(at + 2) };
}

/**
 * One line of the result: what happened to one item or step.
 * @typedef {object} Row
 * @property {"ok" | "fail" | "info"} state
 * @property {string} title
 * @property {string} [note]
 * @property {string} [output] real output, for a failure
 * @property {string} [tag] word in the pill, when the one of the state does not fit
 */

/**
 * "1 pasta" / "3 pastas".
 * @param {number} n
 * @param {string} one
 * @param {string} many
 */
export function plural(n, one, many) {
  return `${n} ${n === 1 ? one : many}`;
}

/** "1 mudança" / "3 mudanças". @param {number} n */
export function changes(n) {
  return plural(n, "mudança", "mudanças");
}

/**
 * The builds the review showed, as apply and rollback check them: name, sha and the digest
 * of the commands, since the commands on screen have their secrets masked.
 * @param {StatusView} plan
 */
export function reviewed(plan) {
  return plan.builds.map((b) => ({ name: b.name, sha: b.sha, commands_digest: b.commands_digest }));
}

/**
 * The commit of the plan is the one already applied, yet something is still pending: an
 * apply ended with failures (the core records the commit anyway) or a tracked item was
 * changed by hand. The arrow "x → x" would only confuse.
 * @param {StatusView} plan
 */
export function isPending(plan) {
  return plan.applied !== null && plan.applied === plan.remote && countChanges(plan) > 0;
}

/**
 * One line of the result. The pill already says applied or failed, so the note adds only
 * what the pill does not.
 * @param {ApplyEvent} event
 * @returns {Row}
 */
export function describe(event) {
  switch (event.event) {
    case "build_started":
      return { state: "info", tag: "andamento", title: `Build do mcp ${event.name} (${shortSha(event.sha)})…` };
    case "build_done":
      return { state: "ok", tag: "build", title: `Build do mcp ${event.name}`, note: "concluído" };
    case "build_failed":
      return { state: "fail", title: `Build do mcp ${event.name}`, note: "o mcp foi pulado", output: event.error };
    case "backup_failed":
      return { state: "fail", title: `${event.agent}: backup`, note: "nada deste agente foi escrito", output: event.error };
    case "written":
      return { state: "ok", title: `${event.agent} · ${event.kind} ${event.name}`, note: op(event.action).done };
    case "item_failed":
      return { state: "fail", title: `${event.agent} · ${event.kind} ${event.name}`, output: event.error };
    case "state_save_failed":
      return { state: "fail", title: "Gravar state.json", output: event.error };
    case "cleaned":
      return { state: "info", tag: "limpeza", title: `Limpeza: ${plural(event.count, "item sem uso ou antigo removido", "itens sem uso ou antigos removidos")}` };
    case "cleanup_failed":
      return { state: "info", tag: "aviso", title: "Limpeza do cache", note: "não afeta o apply", output: event.error };
    default:
      return { state: "info", title: String(event.event) };
  }
}

/**
 * Rows of a finished apply, what failed first (it is what needs a decision).
 * @param {ApplyEvent[]} events
 * @returns {{ failed: Row[], rest: Row[] }}
 */
export function splitRows(events) {
  const rows = events.filter((e) => e.event !== "build_started").map(describe);
  return { failed: rows.filter((r) => r.state === "fail"), rest: rows.filter((r) => r.state !== "fail") };
}

/**
 * Totals of an apply, as the closing line shows them.
 * @param {Applied} applied
 */
export function summarize(applied) {
  return {
    applied: applied.events.filter((e) => e.event === "written").length,
    skipped: applied.skipped.length,
    failed: applied.failures,
  };
}

/**
 * The closing line: "5 aplicados · 1 pulado · 0 falhas".
 * @param {{ applied: number, skipped: number, failed: number }} sum
 */
export function closing(sum) {
  return [plural(sum.applied, "aplicado", "aplicados"), plural(sum.skipped, "pulado", "pulados"), plural(sum.failed, "falha", "falhas")].join(" · ");
}

/**
 * True when the apply or the rollback was refused before writing anything: the repo, the
 * history or a build changed since the review, or a build ran without consent. The core ends
 * those messages, and only those, with "nada foi aplicado".
 * @param {string} text the error, as it came
 */
export function nothingApplied(text) {
  // The second ending is `quit::REFUSED_WHILE_INSTALLING` of the app.
  return /(nada foi aplicado(; revise de novo)?|Nada foi alterado\. Próximo passo: espere o app reabrir e tente de novo\.)$/.test(text.trim());
}
