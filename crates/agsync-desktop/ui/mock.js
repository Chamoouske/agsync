/** @type {import("./ipc.js").StatusView} */
const status = {
  repo: "git@github.com:exemplo/agsync-config.git",
  git_ref: "main",
  profiles: ["base", "trabalho"],
  applied: "3f2a9c1",
  remote: "8d41e07",
  agents: [
    {
      agent: "claude",
      changes: [
        { kind: "mcp", name: "github", action: "add", detail: "npx -y @modelcontextprotocol/server-github", origin: null },
        { kind: "skill", name: "review", action: "update", detail: null, origin: null },
      ],
    },
    {
      agent: "codex",
      changes: [
        { kind: "plugin", name: "linear", action: "conflict", detail: "linear@exemplo", origin: "git@github.com:exemplo/time.git" },
      ],
    },
  ],
  builds: [
    {
      name: "linear",
      repo: "https://github.com/exemplo/linear-plugin.git",
      git_ref: "v1.2.0",
      sha: "a1b2c3d",
      commands: ["npm ci", "npm run build"],
      origin: "git@github.com:exemplo/time.git",
    },
  ],
  warnings: ["codex: plugin linear já existe instalado à mão"],
  skipped: ["antigravity: agy não encontrado no PATH"],
};

const commands = { status };

/**
 * Fixed sample answer of a Tauri command, for the frontend in a plain browser.
 * @param {string} command
 * @returns {Promise<any>}
 */
export async function mock(command) {
  if (!(command in commands)) {
    throw new Error(`mock sem o comando ${command}`);
  }
  return structuredClone(commands[command]);
}
