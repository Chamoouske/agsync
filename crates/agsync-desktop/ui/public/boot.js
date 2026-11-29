/*
 * Last resort. If the app's own script never draws anything (it failed to load, or threw before
 * the first screen), the page would stay blank. Four seconds after the load this says so,
 * with what the browser reported and the next step. Plain script: it must not depend on the
 * thing it watches. main.js sets window.__agsyncBooted once the first screen is drawn.
 */
(function () {
  var seen = [];
  window.addEventListener(
    "error",
    function (event) {
      var target = event.target && (event.target.src || event.target.href);
      seen.push(event.message || (target ? "não carregou " + target : "erro de carregamento"));
    },
    true
  );
  window.addEventListener("unhandledrejection", function (event) {
    seen.push(String(event.reason && event.reason.message ? event.reason.message : event.reason));
  });
  setTimeout(function () {
    var main = document.getElementById("main");
    if (window.__agsyncBooted || !main || main.childNodes.length > 0) {
      return;
    }
    var output = seen.length > 0 ? seen.join("\n") : "a tela não foi desenhada e o navegador não informou erro";
    var box = document.createElement("div");
    box.className = "banner bad";
    box.setAttribute("role", "alert");
    var body = document.createElement("div");
    body.className = "grow";
    var title = document.createElement("div");
    title.className = "t";
    title.textContent = "O app não conseguiu abrir a tela";
    var text = document.createElement("p");
    text.className = "mono";
    text.textContent = output;
    var next = document.createElement("p");
    next.className = "muted";
    next.textContent = "Próximo passo: recarregue. Se continuar, abra o log do app e rode agsync status no terminal.";
    var where = document.createElement("p");
    where.className = "muted mono";
    where.textContent = "Log: %LOCALAPPDATA%\\agsync\\logs\\app.log (Windows) ou ~/.local/share/agsync/logs/app.log (Linux e macOS)";
    var actions = document.createElement("div");
    actions.className = "actions";
    var reload = document.createElement("button");
    reload.type = "button";
    reload.className = "btn pri";
    reload.textContent = "Recarregar";
    reload.addEventListener("click", function () {
      location.reload();
    });
    actions.appendChild(reload);
    body.appendChild(title);
    body.appendChild(text);
    body.appendChild(next);
    body.appendChild(where);
    box.appendChild(body);
    box.appendChild(actions);
    main.appendChild(box);
    try {
      if (window.__TAURI__) {
        window.__TAURI__.core.invoke("log_ui_error", { source: "boot", message: output, stack: null }).catch(function () {});
      }
    } catch (e) {
      /* the page already says it; a lost log line must not add a second failure */
    }
  }, 4000);
})();
