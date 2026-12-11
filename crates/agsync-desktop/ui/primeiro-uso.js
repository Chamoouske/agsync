/**
 * "Primeiro uso": the assistant of `agsync init`. Steps 1 and 2 are here: the repository (url,
 * ref, profiles) and the test of the access. The test reads the repo and its `agsync.yaml` and
 * writes nothing of the machine; only the save button ("Salvar e continuar", or "Seguir mesmo
 * assim" after a test that found a problem) writes `machine.toml`. Steps 3 to 5
 * (schedule, shell hook, first apply) are in `passos.js` and run after it. The menu entry stays
 * while the assistant runs and goes away when it ends. The agent never asks for a password: a
 * repo that git cannot reach shows git's own output and the hint for the credential.
 */
import { banner, button, el, pill } from "./dom.js";
import { logButton, reportFailure } from "./erro.js";
import { addProfiles, formErrors, probeSummary, STEPS, wantedRef } from "./assistente.js";
import { invoke } from "./ipc.js";
import { laterSteps } from "./passos.js";

const form = { url: "", ref: "", profiles: [] };
const state = {
  step: 1,
  /** Shown under the fields after a try to test with the form wrong. */
  errors: {},
  /** idle → testing → done | failed */
  test: "idle",
  probe: null,
  failure: "",
  slow: false,
  saving: false,
  saveError: "",
};

const root = el("div", { className: "stack primeiro-uso" });
let runs = 0;

const later = laterSteps({ redraw: (focus) => draw(focus), next, finish });

/** Goes to the following step; the shell step reads the profiles when it opens. */
function next() {
  state.step += 1;
  state.step === 4 ? later.enterHook() : draw("titulo-passo");
}

/** The assistant ends: the menu entry goes, the form is cleared and the chosen screen opens. */
function finish(hash) {
  window.dispatchEvent(new CustomEvent("agsync:wizard", { detail: false }));
  later.reset();
  form.url = "";
  form.ref = "";
  form.profiles = [];
  Object.assign(state, { step: 1, test: "idle", probe: null, errors: {}, saveError: "" });
  location.hash = hash;
}

/** The steps of the screen, by number. */
function currentStep() {
  switch (state.step) {
    case 1: return repoStep();
    case 2: return accessStep();
    case 3: return later.schedule();
    case 4: return later.hook();
    default: return later.last(state.test === "done" ? probeSummary(state.probe, form.profiles).yaml : null);
  }
}

function message(error) {
  return error instanceof Error ? error.message : String(error);
}

/** The content of the screen. */
export function mountFirstUse() {
  if (root.childElementCount === 0) {
    draw();
  }
  return root;
}

/** Redraws, and puts the keyboard on `focus` (an id) when given, else where it was. */
function draw(focus = "") {
  const was = root.contains(document.activeElement) ? document.activeElement.id : "";
  try {
    root.replaceChildren(indicator(), currentStep());
  } catch (error) {
    root.replaceChildren(el("p", { textContent: "Esta tela não pôde ser mostrada. Recarregue o app." }));
    reportFailure("tela", error);
    return;
  }
  (focus || was) && root.querySelector(`#${focus || was}`)?.focus({ preventScroll: true });
}

/** The five steps; the current one is marked. */
function indicator() {
  const now = el("p", { className: "muted", textContent: `Passo ${state.step} de ${STEPS.length}: ${STEPS[state.step - 1]}` });
  return el("div", { className: "stack" }, now, stepList());
}

function stepList() {
  return el("ol", { className: "steps", attrs: { "aria-label": "Passos do assistente" } },
    ...STEPS.map((name, i) => {
      const n = i + 1;
      const item = el("li", { className: n === state.step ? "now" : n < state.step ? "done" : "" },
        el("span", { className: "n", textContent: String(n) }), name);
      if (n === state.step) {
        item.setAttribute("aria-current", "step");
      }
      return item;
    }));
}

function field(id, label, input, error, help) {
  return el("div", { className: "field" },
    el("label", { htmlFor: id, textContent: label }), input,
    help ? el("p", { className: "muted", id: `${id}-ajuda`, textContent: help }) : "",
    error ? el("p", { className: "alert-bad", id: `${id}-erro`, textContent: error, attrs: { role: "alert" } }) : "");
}

function textInput(id, value, placeholder, onInput, errored) {
  const input = el("input", { id, type: "text", value, placeholder, autocomplete: "off", spellcheck: false, className: "mono",
    oninput: () => onInput(input.value) });
  input.setAttribute("aria-describedby", errored ? `${id}-ajuda ${id}-erro` : `${id}-ajuda`);
  if (errored) {
    input.setAttribute("aria-invalid", "true");
  }
  return input;
}

/** Step 1: url, ref and profiles. */
function repoStep() {
  const url = field("campo-url", "URL do repo",
    textInput("campo-url", form.url, "git@github.com:exemplo/agsync-config.git", (v) => { form.url = v; }, state.errors.url),
    state.errors.url, "O repo de configuração do agsync. O agsync nunca pede senha: a credencial precisa estar no git ou no ssh-agent.");
  const ref = field("campo-ref", "Ref",
    textInput("campo-ref", form.ref, "main", (v) => { form.ref = v; }, state.errors.ref),
    state.errors.ref, "Branch, tag ou commit completo a seguir. Vazio: main.");
  const next = button("Testar acesso", "btn pri", false, test);
  next.id = "btn-testar";
  return el("section", { className: "panel", attrs: { "aria-label": "Repositório" } },
    el("header", {}, el("h2", { id: "titulo-repo", textContent: "Repositório", tabIndex: -1 })),
    el("div", { className: "body stack" }, el("p", { className: "step-lead", textContent: "Onde está o agsync.yaml desta máquina." }),
      url, ref, profilesField(), el("div", { className: "actions" }, next)));
}

/** The profiles as chips, each removable, and a field to add more. */
function profilesField() {
  const input = el("input", { id: "campo-perfil", type: "text", autocomplete: "off", spellcheck: false, className: "mono", placeholder: "work",
    onkeydown: (event) => {
      if (event.key === "Enter") {
        event.preventDefault();
        add();
      }
    } });
  const add = () => {
    form.profiles = addProfiles(form.profiles, input.value);
    delete state.errors.profiles;
    draw("campo-perfil");
  };
  const chips = el("ul", { className: "chips", attrs: { "aria-label": "Perfis escolhidos" } },
    ...form.profiles.map((name) => el("li", { className: "chip" }, el("span", { className: "mono", textContent: name }),
      el("button", { type: "button", className: "x", textContent: "×", title: `Remover o perfil ${name}`,
        attrs: { "aria-label": `Remover o perfil ${name}` },
        onclick: () => {
          form.profiles = form.profiles.filter((p) => p !== name);
          draw("campo-perfil");
        } }))));
  input.setAttribute("aria-describedby", state.errors.profiles ? "campo-perfil-ajuda campo-perfil-erro" : "campo-perfil-ajuda");
  if (state.errors.profiles) {
    input.setAttribute("aria-invalid", "true");
  }
  input.setAttribute("aria-label", "Novo perfil");
  const row = el("div", { className: "row" }, input, button("Adicionar", "btn", false, add));
  const error = state.errors.profiles;
  return el("fieldset", { className: "field" },
    el("legend", { textContent: "Perfis" }), el("div", { className: "stack" }, chips, row),
    el("p", { className: "muted", id: "campo-perfil-ajuda", textContent: "Ao menos um. Enter adiciona; separe vários por vírgula ou espaço." }),
    error ? el("p", { className: "alert-bad", id: "campo-perfil-erro", textContent: error, attrs: { role: "alert" } }) : "");
}

/** Goes to step 2 and tests the repo, unless the form is wrong. */
async function test() {
  state.errors = formErrors(form);
  if (Object.keys(state.errors).length > 0) {
    draw(state.errors.url ? "campo-url" : state.errors.ref ? "campo-ref" : "campo-perfil");
    return;
  }
  state.step = 2;
  await runTest();
}

async function runTest() {
  const mine = ++runs;
  Object.assign(state, { test: "testing", probe: null, failure: "", slow: false, saveError: "" });
  draw("titulo-acesso");
  try {
    const probe = await invoke("init_test", { url: form.url.trim(), gitRef: wantedRef(form.ref), profiles: form.profiles }, undefined,
      { onSlow: () => { if (mine === runs) { saySlow(); } } });
    if (mine !== runs) {
      return;
    }
    Object.assign(state, { test: "done", probe });
  } catch (error) {
    if (mine !== runs) {
      return;
    }
    Object.assign(state, { test: "failed", failure: message(error) });
  }
  draw("titulo-acesso");
}

const SLOW_TEXT = "Ainda lendo: um repo grande ou uma rede lenta leva mais tempo. Pode esperar.";

/** The test is slow: the text goes into the live region already on screen, so it is said once. */
function saySlow() {
  state.slow = true;
  root.querySelector("#aviso-lento")?.replaceChildren(SLOW_TEXT);
}

/** Step 2: what the test found. */
function accessStep() {
  const body = [];
  if (state.test === "testing") {
    body.push(el("div", { className: "banner info" },
      el("div", { className: "spin", attrs: { role: "status", "aria-label": "Carregando" } }),
      el("div", { className: "grow" }, el("div", { className: "t" }, "Testando o acesso ao repo…"),
        el("p", { className: "muted" }, "Em curso: ", el("code", {}, "git ls-remote"), " e leitura do agsync.yaml."),
        el("p", { className: "muted", id: "aviso-lento", attrs: { role: "status", "aria-live": "polite" } }, state.slow ? SLOW_TEXT : ""))));
  } else if (state.test === "failed") {
    body.push(failureBanner());
  } else if (state.probe) {
    body.push(...result(probeSummary(state.probe, form.profiles)));
  }
  const tested = state.test === "done";
  const sure = tested && probeSummary(state.probe, form.profiles).yaml === "valid";
  const name = sure ? "Salvar e continuar" : "Seguir mesmo assim";
  const save = button(state.saving ? "Salvando…" : name, sure ? "btn pri" : "btn", !tested || state.saving, saveAndGo);
  save.id = "btn-salvar";
  const again = button("Testar de novo", "btn", state.test === "testing" || state.saving, () => runTest());
  again.id = "btn-de-novo";
  const back = button("Voltar", "btn", state.saving, () => {
    runs += 1;
    state.step = 1;
    draw("titulo-repo");
  });
  back.id = "btn-voltar";
  return el("section", { className: "panel", attrs: { "aria-label": "Acesso ao repo" } },
    el("header", {}, el("h2", { id: "titulo-acesso", textContent: "Acesso ao repo", tabIndex: -1 })),
    el("div", { className: "body stack" }, el("p", { className: "step-lead", textContent: "Confere se esta máquina consegue ler o repo. O agsync nunca pede senha." }),
      ...body, ...saveNote(tested ? name : ""), el("div", { className: "actions" }, back, again, save),
      tested && !sure ? el("p", { className: "muted", textContent: "O primeiro apply será pulado." }) : "",
      state.test === "failed" ? el("p", { className: "muted", textContent: "Seguir mesmo assim só vale depois de um teste que termine, mesmo com o repo inacessível: use Testar de novo." }) : ""));
}

/** The banner of a test that could not run at all (the command failed). */
function failureBanner() {
  const note = el("p", { className: "muted", attrs: { role: "status" } });
  const box = banner("bad", "Não consegui testar o acesso", state.failure, el("div", { className: "actions" }, logButton(note)));
  box.setAttribute("role", "alert");
  box.querySelector(".grow").append(el("p", { className: "muted" }, "Próximo passo: use Testar de novo. Se continuar, rode ", el("code", {}, "agsync doctor"), " no terminal."), note);
  return box;
}

/** What the test found: reached or not, and what `agsync.yaml` says. */
function result(sum) {
  if (!sum.reachable) {
    const box = banner("bad", "Não foi possível ler o repo", sum.reason);
    const grow = box.querySelector(".grow");
    box.setAttribute("role", "alert");
    if (sum.hint) {
      grow.append(el("p", {}, sum.hint));
    }
    grow.append(el("p", { className: "muted" }, "Próximo passo: confira a URL e a credencial desta máquina (chave SSH, credential helper ou token na URL)."));
    return [box];
  }
  if (sum.yaml === "valid") {
    const names = sum.repoProfiles.length > 0 ? sum.repoProfiles.join(", ") : "nenhum declarado";
    const out = [banner("ok", `Acesso ok. Commit ${sum.commit}, agsync.yaml válido, perfis: ${names}.`)];
    out[0].setAttribute("role", "status");
    if (sum.unknown.length > 0) {
      out.push(banner("warn", `${sum.unknown.length === 1 ? "Este perfil não existe" : "Estes perfis não existem"} no repo: ${sum.unknown.join(", ")}`,
        "Itens limitados a eles não valem aqui. Volte e corrija, ou siga se foi de propósito."));
    }
    return out;
  }
  const box = banner("bad", "agsync.yaml inválido", sum.yamlError);
  box.setAttribute("role", "alert");
  box.querySelector(".grow").append(el("p", { className: "muted" }, `Acesso ok. Commit ${sum.commit}, mas o agsync.yaml não valida. Próximo passo: corrija o agsync.yaml no repo e use Testar de novo.`));
  return [box];
}

/**
 * What the save button does, said before it is pressed by the name it has now ("Salvar e
 * continuar" or "Seguir mesmo assim"), and the failure of the last try. No name: not tested yet.
 */
function saveNote(name) {
  const note = name ? `${name} grava o machine.toml desta máquina; depois vêm o agendamento, o hook de shell e o primeiro apply.` : "";
  return [note ? el("p", { className: "muted", textContent: note }) : "", state.saveError ? saveFailure() : ""];
}

function saveFailure() {
  const note = el("p", { className: "muted", attrs: { role: "status" } });
  const box = banner("bad", "Não consegui salvar a configuração", state.saveError, el("div", { className: "actions" }, logButton(note)));
  box.id = "erro-salvar";
  box.tabIndex = -1;
  box.setAttribute("role", "alert");
  box.querySelector(".grow").append(note);
  return box;
}

/**
 * Writes machine.toml and goes on to the schedule; the menu keeps the screen until the end. The
 * button is disabled while it saves, so the keyboard waits on the title, and goes to the error
 * when the save fails.
 */
async function saveAndGo() {
  state.saving = true;
  state.saveError = "";
  draw("titulo-acesso");
  try {
    await invoke("init_save", { url: form.url.trim(), gitRef: wantedRef(form.ref), profiles: form.profiles });
    state.saving = false;
    window.dispatchEvent(new CustomEvent("agsync:wizard", { detail: true }));
    state.step = 3;
    draw("titulo-passo");
  } catch (error) {
    state.saving = false;
    state.saveError = message(error);
    draw("erro-salvar");
  }
}
