/**
 * Just enough of a browser for `node --test` to draw a screen: elements with text, attributes
 * and children, `querySelector` by `#id`, `.class` or `[attr]`, and a window whose events a test
 * can fire. Not a test file itself: a test installs it before importing the screen.
 */

class FakeElement {
  constructor(tag) {
    this.tagName = tag.toUpperCase();
    this.childNodes = [];
    this.parentElement = null;
    this.attributes = new Map();
    this.className = "";
    this.id = "";
  }

  get textContent() {
    return this.childNodes.map((c) => (typeof c === "string" ? c : c.textContent)).join("");
  }

  set textContent(text) {
    this.replaceChildren(String(text ?? ""));
  }

  append(...children) {
    for (const child of children) {
      if (child instanceof FakeElement) {
        child.parentElement = this;
      }
      this.childNodes.push(child instanceof FakeElement ? child : String(child));
    }
  }

  replaceChildren(...children) {
    this.childNodes = [];
    this.append(...children);
  }

  setAttribute(name, value) {
    this.attributes.set(name, String(value));
  }

  getAttribute(name) {
    return this.attributes.get(name) ?? null;
  }

  contains(node) {
    for (let at = node; at; at = at.parentElement) {
      if (at === this) {
        return true;
      }
    }
    return false;
  }

  focus() {
    globalThis.document.activeElement = this;
  }

  matches(selector) {
    if (selector.startsWith("#")) {
      return this.id === selector.slice(1);
    }
    if (selector.startsWith(".")) {
      return this.className.split(/\s+/).includes(selector.slice(1));
    }
    if (selector.startsWith("[") && selector.endsWith("]")) {
      return this.attributes.has(selector.slice(1, -1));
    }
    return this.tagName === selector.toUpperCase();
  }

  querySelectorAll(selector) {
    const found = [];
    for (const child of this.childNodes) {
      if (child instanceof FakeElement) {
        if (child.matches(selector)) {
          found.push(child);
        }
        found.push(...child.querySelectorAll(selector));
      }
    }
    return found;
  }

  querySelector(selector) {
    return this.querySelectorAll(selector)[0] ?? null;
  }
}

/**
 * Puts a fake `window` and `document` on `globalThis`. `invoke` answers the IPC commands, as
 * the Tauri core would. Returns `fire(type)`, which runs the window's listeners of that event.
 * @param {(command: string, args?: unknown) => Promise<unknown>} invoke
 */
export function installDom(invoke) {
  const listeners = new Map();
  const documentListeners = new Map();
  globalThis.window = {
    __TAURI__: { core: { invoke } },
    addEventListener(type, listener) {
      listeners.set(type, [...(listeners.get(type) ?? []), listener]);
    },
    dispatchEvent() {
      return true;
    },
  };
  globalThis.document = {
    visibilityState: "visible",
    activeElement: null,
    createElement: (tag) => new FakeElement(tag),
    addEventListener(type, listener) {
      documentListeners.set(type, [...(documentListeners.get(type) ?? []), listener]);
    },
  };
  const fire = (type) => {
    for (const listener of listeners.get(type) ?? []) {
      listener();
    }
  };
  fire.document = (type) => {
    for (const listener of documentListeners.get(type) ?? []) {
      listener();
    }
  };
  return fire;
}
