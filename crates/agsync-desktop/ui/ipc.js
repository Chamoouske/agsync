/**
 * `StatusView` of `agsync_core::report`, as the `status` command serializes it.
 * @typedef {object} StatusView
 * @property {string} repo
 * @property {string} git_ref
 * @property {string[]} profiles
 * @property {string | null} applied
 * @property {string} remote
 * @property {AgentChanges[]} agents
 * @property {BuildView[]} builds
 * @property {string[]} warnings
 * @property {string[]} skipped
 */

/**
 * @typedef {object} AgentChanges
 * @property {string} agent
 * @property {ChangeView[]} changes
 */

/**
 * @typedef {object} ChangeView
 * @property {"mcp" | "skill" | "plugin"} kind
 * @property {string} name
 * @property {"add" | "update" | "overwrite" | "adopt" | "conflict" | "remove" | "forget" | "keep"} action
 * @property {string | null} detail
 * @property {string | null} origin
 */

/**
 * @typedef {object} BuildView
 * @property {string} name
 * @property {string} repo
 * @property {string} git_ref
 * @property {string} sha
 * @property {string[]} commands
 * @property {string | null} origin
 */

/**
 * One step of an apply, as `agsync_core::apply::Event` serializes it.
 * @typedef {{ event: "build_started", name: string, sha: string }
 *   | { event: "build_done", name: string }
 *   | { event: "build_failed", name: string, error: string }
 *   | { event: "backup_failed", agent: string, error: string }
 *   | { event: "written", agent: string, kind: string, name: string, action: ChangeView["action"] }
 *   | { event: "item_failed", agent: string, kind: string, name: string, error: string }
 *   | { event: "state_save_failed", error: string }
 *   | { event: "cleaned", count: number }
 *   | { event: "cleanup_failed", error: string }} ApplyEvent
 */

/**
 * `Applied` of `agsync_core::apply`, as the `apply` command returns it.
 * @typedef {object} Applied
 * @property {{ agents: AgentChanges[], builds: BuildView[], warnings: string[] }} plan
 * @property {string[]} skipped
 * @property {boolean} imported_build
 * @property {boolean} pending
 * @property {boolean} confirmed
 * @property {ApplyEvent[]} events every step, in order; the same ones `onEvent` got
 * @property {number} failures builds, backups and items that failed; the rest was applied
 * @property {boolean} mcp_written
 * @property {string[]} hints
 */

/**
 * Runs a Tauri command, or its mock when the page is open in a plain browser.
 * @param {string} command
 * @param {Record<string, unknown>} [args]
 * @param {(event: ApplyEvent) => void} [onEvent] steps of the command as they happen
 * @returns {Promise<any>}
 */
export async function invoke(command, args, onEvent) {
  if (window.__TAURI__) {
    const { core } = window.__TAURI__;
    if (onEvent) {
      const channel = new core.Channel();
      channel.onmessage = onEvent;
      return core.invoke(command, { ...args, onEvent: channel });
    }
    return core.invoke(command, args);
  }
  const { mock } = await import("./mock.js");
  return mock(command, args, onEvent);
}
