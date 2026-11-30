import { readFileSync } from "node:fs";
import { defineConfig } from "vite";

// Tauri only injects `devCsp` into its own protocol assets, never into the page served by `devUrl`.
// So the dev server sends the same policy as a header, read from `tauri.conf.json` (single source),
// in `cargo tauri dev` and in the plain browser mode alike.
const conf = JSON.parse(readFileSync(new URL("../tauri.conf.json", import.meta.url), "utf8"));

export default defineConfig({
  server: {
    headers: { "Content-Security-Policy": conf.app.security.devCsp },
  },
});
