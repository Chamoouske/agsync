import { button, el } from "./dom.js";
import { reportFailure } from "./erro.js";
import { invoke } from "./ipc.js";

/** The dialog on screen, so a second "Sair" does not stack another. */
let asking = null;

/**
 * "Sair" during an apply (the app sends `agsync:sair`): quitting now would leave the
 * configuration half written. "Esperar" has the focus, and Esc waits too. "Sair" asks the app
 * to exit when the apply ends, after its last write.
 */
export function askQuit() {
  if (asking?.open) {
    return;
  }
  const wait = button("Esperar", "btn pri", false, () => dialog.close("wait"));
  const quit = button("Sair", "btn", false, () => {
    dialog.close("quit");
    invoke("quit_confirmed").catch((error) => reportFailure("sair", error));
  });
  const dialog = el("dialog", { className: "dlg", attrs: { "aria-labelledby": "sair-title", "aria-describedby": "sair-text" } },
    el("h2", { id: "sair-title", textContent: "Sair do agsync?" }),
    el("div", { id: "sair-text", className: "stack" },
      el("p", {}, "Uma aplicação está em andamento. Parar agora deixaria a configuração pela metade."),
      el("p", {}, "Sair fecha o app quando a aplicação terminar. Esperar deixa o app aberto.")),
    el("div", { className: "actions" }, quit, wait));
  dialog.addEventListener("close", () => dialog.remove());
  document.body.append(dialog);
  dialog.showModal();
  wait.focus();
  asking = dialog;
}
