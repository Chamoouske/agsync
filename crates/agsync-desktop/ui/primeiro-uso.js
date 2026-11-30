/**
 * "Primeiro uso": the assistant of `agsync init`. This screen has its first two steps: the
 * repository (url, ref, profiles) and the test of the access. The test reads the repo and its
 * `agsync.yaml` and writes nothing of the machine; only "Salvar e continuar" writes
 * `machine.toml`, and the menu entry goes away with it. The agent never asks for a password: a
 * repo that git cannot reach shows git's own output and the hint for the credential.
 */
import { banner, button, el, pill } from "./dom.js";
import { logButton, reportFailure } from "./erro.js";
import { addProfiles, BUILT_STEPS, formErrors, probeSummary, STEPS, wantedRef } from "./assistente.js";
import { invoke } from "./ipc.js";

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
    root.replaceChildren(indicator(), state.step === 1 ? repoStep() : accessStep());
  } catch (error) {
    root.replaceChildren(el("p", { textContent: "Esta tela não pôde ser mostrada. Recarregue o app." }));
    reportFailure("tela", error);
    return;
  }
  (focus || was) && root.querySelector(`#${focus || was}`)?.focus({ preventScroll: true });
}

/** The five steps; the current one is marked, the ones not built yet say so. */
function indicator() {
  const now = el("p", { className: "muted", textContent: `Passo ${state.step} de ${STEPS.length}: ${STEPS[state.step - 1]}` });
  return el("div", { className: "stack" }, now, stepList());
}

function stepList() {
  return el("ol", { className: "steps", attrs: { "aria-label": "Passos do assistente" } },
    ...STEPS.map((name, i) => {
      const n = i + 1;
      const item = el("li", { className: n === state.step ? "now" : n < state.step ? "done" : "" },
        el("span", { className: "n", textContent: String(n) }), name,
        n > BUILT_STEPS ? el("span", { className: "muted", textContent: " (em breve)" }) : "");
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
  if (errored) {
    input.setAttribute("aria-invalid", "true");
    input.setAttribute("aria-describedby", `${id}-erro`);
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
  if (state.errors.profiles) {
    input.setAttribute("aria-invalid", "true");
    input.setAttribute("aria-describedby", "campo-perfil-erro");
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
      { onSlow: () => { if (mine === runs) { state.slow = true; draw(); } } });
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

/** Step 2: what the test found. */
function accessStep() {
  const body = [];
  if (state.test === "testing") {
    body.push(el("div", { className: "banner info" },
      el("div", { className: "spin", attrs: { role: "status", "aria-label": "Carregando" } }),
      el("div", { className: "grow" }, el("div", { className: "t" }, "Testando o acesso ao repo…"),
        el("p", { className: "muted" }, "Em curso: ", el("code", {}, "git ls-remote"), " e leitura do agsync.yaml."),
        state.slow ? el("p", { className: "muted" }, "Ainda lendo: um repo grande ou uma rede lenta leva mais tempo. Pode esperar.") : "")));
  } else if (state.test === "failed") {
    body.push(failureBanner());
  } else if (state.probe) {
    body.push(...result(probeSummary(state.probe, form.profiles)));
  }
  const tested = state.test === "done";
  const sure = tested && probeSummary(state.probe, form.profiles).yaml === "valid";
  const save = button(state.saving ? "Salvando…" : sure ? "Salvar e continuar" : "Seguir mesmo assim", sure ? "btn pri" : "btn", !tested || state.saving, saveAndGo);
  save.id = "btn-salvar";
  const again = button("Testar de novo", "btn", state.test === "testing", () => runTest());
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
      ...body, ...notBuilt(tested), el("div", { className: "actions" }, back, again, save),
      tested && !sure ? el("p", { className: "muted", textContent: "O primeiro apply será pulado." }) : ""));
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

/** Steps 3 to 5 come in the next PR; saying so keeps "Salvar e continuar" honest. */
function notBuilt(tested) {
  const note = tested ? "Ao salvar, esta máquina fica configurada e o app vai para o Painel. Os passos 3 a 5 (agendamento, hook de shell e primeiro apply) ainda não estão aqui: para o agendamento e o hook, rode agsync init no terminal; o primeiro apply sai por Verificar agora e Revisar, no Painel."
    : "";
  return [note ? el("p", { className: "muted", textContent: note }) : "", state.saveError ? saveFailure() : ""];
}

function saveFailure() {
  const note = el("p", { className: "muted", attrs: { role: "status" } });
  const box = banner("bad", "Não consegui salvar a configuração", state.saveError, el("div", { className: "actions" }, logButton(note)));
  box.setAttribute("role", "alert");
  box.querySelector(".grow").append(note);
  return box;
}

/** Writes machine.toml and goes to the Painel, which reads it and shows the repo. */
async function saveAndGo() {
  state.saving = true;
  state.saveError = "";
  draw("btn-salvar");
  try {
    await invoke("init_save", { url: form.url.trim(), gitRef: wantedRef(form.ref), profiles: form.profiles });
    state.saving = false;
    form.url = "";
    form.ref = "";
    form.profiles = [];
    Object.assign(state, { step: 1, test: "idle", probe: null });
    location.hash = "#painel";
  } catch (error) {
    state.saving = false;
    state.saveError = message(error);
    draw("btn-salvar");
  }
}
