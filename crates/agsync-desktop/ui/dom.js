/**
 * Element with properties and children; `attrs` are set as attributes (`role`, `aria-*`).
 * @param {string} tag
 * @param {Record<string, any>} [props]
 * @param {...(Node | string)} children
 * @returns {HTMLElement}
 */
export function el(tag, props = {}, ...children) {
  const { attrs, ...rest } = props;
  const node = Object.assign(document.createElement(tag), rest);
  for (const [name, value] of Object.entries(attrs ?? {})) {
    node.setAttribute(name, value);
  }
  node.append(...children);
  return node;
}

/**
 * Message box: `kind` is ok, warn, bad or info. `text` is shown in mono (command output).
 * @param {"ok" | "warn" | "bad" | "info"} kind
 * @param {string} title
 * @param {string} [text]
 * @param {Node | string} [action]
 */
export function banner(kind, title, text, action) {
  return el("div", { className: `banner ${kind}` },
    el("div", { className: "grow" }, el("div", { className: "t" }, title), text ? el("p", { className: "mono" }, text) : ""),
    action ?? "");
}

export function pill(kind, text) {
  return el("span", { className: `pill ${kind}` }, text);
}

export function button(text, className, disabled = false, onclick = null) {
  return el("button", { type: "button", className, disabled, textContent: text, onclick });
}

/** What stands for a secret in the text the core sends, as `secret::MASK` writes it. */
const MASK = "***";

/**
 * `text` as children for `el`: the same text on screen, each `***` in a span the screen reader
 * announces as "dados ocultos" instead of "asteriscos".
 * @param {string} text
 * @returns {(Node | string)[]}
 */
export function withHidden(text) {
  const out = [];
  text.split(MASK).forEach((part, i) => {
    if (i > 0) {
      out.push(el("span", { attrs: { role: "img", "aria-label": "dados ocultos" } }, MASK));
    }
    if (part !== "") {
      out.push(part);
    }
  });
  return out;
}
