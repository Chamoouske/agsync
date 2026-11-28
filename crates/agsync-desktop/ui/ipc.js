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
 * Runs a Tauri command, or its mock when the page is open in a plain browser.
 * @param {string} command
 * @param {Record<string, unknown>} [args]
 * @returns {Promise<any>}
 */
export async function invoke(command, args) {
  if (window.__TAURI__) {
    return window.__TAURI__.core.invoke(command, args);
  }
  const { mock } = await import("./mock.js");
  return mock(command, args);
}
