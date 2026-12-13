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
const RELEASES = "https://github.com/Chamoouske/agsync/releases";

/**
 * The question before updating agsync, or `null` without a newer version. Installed by Scoop,
 * the app does not run anything: Scoop does not update an agsync that is running, so it only
 * shows the command. An app that updates itself (Windows installers and AppImage) runs
 * `update_app`, which installs the new app with its CLI and reopens it. Shipped by the deb, it
 * only points to the new package, which updates the app and the CLI together. A CLI on its own
 * runs `update_cli`. `invoke` is the command "Atualizar" calls; `command`, what the user sees to
 * run, if anything.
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
      text: "O agsync foi instalado pelo Scoop, que atualiza o app e a CLI juntos, mas não com o app aberto. Feche o app em Sair, na bandeja, rode no terminal o comando abaixo e abra o agsync de novo pelo menu Iniciar:",
    };
  }
  if (view.app_update) {
    return {
      title,
      run: true,
      invoke: "update_app",
      command: null,
      text: "Baixa o app novo da release, confere a assinatura, instala e reabre o app na versão nova. A CLI vem junto, na mesma versão. Instalado pelo MSI, o Windows pede permissão de administrador; negada, nada é trocado e o app precisa ser aberto de novo.",
    };
  }
  if (view.installer) {
    return {
      title,
      run: false,
      command: RELEASES,
      text: "A CLI veio com o app pelo .deb, que o app não atualiza sozinho. Baixe o agsync-desktop-amd64.deb novo da página de releases e rode sudo apt install ./agsync-desktop-amd64.deb: ele atualiza o app e a CLI juntos, na mesma versão.",
    };
  }
  return {
    title,
    run: true,
    invoke: "update_cli",
    command: "agsync update",
    text: "Roda agsync update: baixa a release, confere o SHA256 e troca o binário da CLI ao lado do app.",
  };
}

/** The tray opened the screen to update: `#bandeja/atualizar`. @param {string} hash */
export function updateAsked(hash) {
  return hash.replace(/^#/, "") === "bandeja/atualizar";
}

/** Megabytes with one decimal and a comma, as `8,4`. @param {number} bytes */
function megabytes(bytes) {
  return (bytes / 1_000_000).toFixed(1).replace(".", ",");
}

/**
 * What the dialog says during `update_app`, for each step it sends.
 * @param {import("./ipc.js").UpdateStep} step
 */
export function updateProgress(step) {
  if (step.kind === "installing") {
    return "Instalando: o app fecha e reabre na versão nova";
  }
  if (!step.total) {
    return `Baixando o app novo: ${megabytes(step.downloaded)} MB`;
  }
  const percent = Math.min(100, Math.floor((step.downloaded / step.total) * 100));
  return `Baixando o app novo: ${megabytes(step.downloaded)} de ${megabytes(step.total)} MB (${percent}%)`;
}
