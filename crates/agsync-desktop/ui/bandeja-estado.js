/**
 * The logic of the Bandeja screen, without the DOM: the four icons of the tray and the question
 * of "Atualizar agsync". The tray itself is drawn by the app (src/tray.rs); this screen shows
 * the same `TrayView` it uses.
 */

const ICONS = [
  { id: "up_to_date", label: "Em dia", kind: "ok" },
  { id: "pending", label: "Mudanças pendentes", kind: "warn" },
  { id: "update", label: "Versão nova do agsync", kind: "info" },
  { id: "problem", label: "Problema", kind: "bad" },
];

/**
 * The four icons, with the one the tray shows now marked.
 * @param {import("./ipc.js").TrayIcon} current
 */
export function icons(current) {
  return ICONS.map((icon) => ({ ...icon, current: icon.id === current }));
}

/** Where the app's new installer is downloaded. */
const RELEASES = "https://github.com/Chamoouske/agsync/releases/latest";

/**
 * The question before updating agsync, or `null` without a newer version. Installed by Scoop,
 * the app does not run anything: Scoop does not update an agsync that is running, so it only
 * shows the command. Otherwise, shipped by the app's installer, it only points to the new installer,
 * which updates the app and the CLI together.
 * @param {import("./ipc.js").TrayView} view
 */
export function updateDialog(view) {
  if (!view.newer) {
    return null;
  }
  const title = `Atualizar agsync de ${view.current} para ${view.newer}?`;
  if (view.scoop) {
    return {
      title,
      run: false,
      command: "scoop update agsync",
      text: "O agsync foi instalado pelo Scoop, que não atualiza um agsync em execução. Rode no terminal:",
    };
  }
  if (view.installer) {
    return {
      title,
      run: false,
      command: RELEASES,
      text: "A CLI veio com o app. Baixe e rode o instalador novo do app: ele atualiza o app e a CLI juntos, na mesma versão.",
    };
  }
  return {
    title,
    run: true,
    command: "agsync update",
    text: "Roda agsync update: baixa a release, confere o SHA256 e troca o binário da CLI ao lado do app.",
  };
}

/** The tray opened the screen to update: `#bandeja/atualizar`. @param {string} hash */
export function updateAsked(hash) {
  return hash.replace(/^#/, "") === "bandeja/atualizar";
}
