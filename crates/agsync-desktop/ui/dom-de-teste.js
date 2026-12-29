/**
 * Just enough of a browser for `node --test` to draw a screen: elements with text, attributes
 * and children, `querySelector` by `#id`, `.class` or `[attr]`, buttons a test can click, dialogs
 * that open and close, and a
 * window whose events a test can fire. Like a browser, the focus only goes to an element in the
 * page (under `document.body`) that is not disabled, and an element that leaves the page or is
 * disabled loses it to the body. Not a test file itself: a test installs it before importing the
 * screen.
 */

class FakeElement {
  constructor(tag) {
    this.tagName = tag.toUpperCase();
    this.childNodes = [];
    this.parentElement = null;
    this.attributes = new Map();
    this.className = "";
    this.id = "";
    this.disabled = false;
    this.hidden = false;
    this.value = "";
    this.listeners = new Map();
  }

  get parentNode() {
    return this.parentElement;
  }

  get children() {
    return this.childNodes.filter((c) => c instanceof FakeElement);
  }

  get childElementCount() {
    return this.children.length;
  }

  get isConnected() {
    let at = this;
    while (at.parentElement) {
      at = at.parentElement;
    }
    return at === globalThis.document.body;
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
        child.remove();
        child.parentElement = this;
      }
      this.childNodes.push(child instanceof FakeElement ? child : String(child));
    }
  }

  replaceChildren(...children) {
    for (const child of this.children) {
      child.parentElement = null;
    }
    this.childNodes = [];
    this.append(...children);
  }

  remove() {
    if (this.parentElement) {
      this.parentElement.childNodes = this.parentElement.childNodes.filter((c) => c !== this);
      this.parentElement = null;
    }
  }

  setAttribute(name, value) {
    this.attributes.set(name, String(value));
  }

  getAttribute(name) {
    return this.attributes.get(name) ?? null;
  }

  hasAttribute(name) {
    return this.attributes.has(name);
  }

  removeAttribute(name) {
    this.attributes.delete(name);
  }

  addEventListener(type, listener) {
    this.listeners.set(type, [...(this.listeners.get(type) ?? []), listener]);
  }

  removeEventListener(type, listener) {
    this.listeners.set(type, (this.listeners.get(type) ?? []).filter((l) => l !== listener));
  }

  contains(node) {
    for (let at = node; at; at = at.parentElement) {
      if (at === this) {
        return true;
      }
    }
    return false;
  }

  closest(selector) {
    for (let at = this; at; at = at.parentElement) {
      if (at.matches(selector)) {
        return at;
      }
    }
    return null;
  }

  focus() {
    if (this.isConnected && !this.disabled) {
      globalThis.document.focused = this;
    }
  }

  showModal() {
    this.open = true;
  }

  close(value = "") {
    this.open = false;
    this.returnValue = value;
    for (const listener of this.listeners.get("close") ?? []) {
      listener();
    }
  }

  click() {
    if (!this.disabled) {
      this.onclick?.({ preventDefault() {} });
    }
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
    for (const child of this.children) {
      if (child.matches(selector)) {
        found.push(child);
      }
      found.push(...child.querySelectorAll(selector));
    }
    return found;
  }

  querySelector(selector) {
    return this.querySelectorAll(selector)[0] ?? null;
  }
}

/**
 * Puts a fake `window`, `document` and `location` on `globalThis`. `invoke` answers the IPC
 * commands, as the Tauri core would. `search` is the query of the page (`?timeout=400` makes
 * `SLOW_MS` 200 ms). Returns `fire(type)`, which runs the window's listeners of that event.
 * @param {(command: string, args?: unknown) => Promise<unknown>} invoke
 * @param {{ search?: string }} [options]
 */
export function installDom(invoke, { search = "" } = {}) {
  const listeners = new Map();
  const documentListeners = new Map();
  globalThis.location = { search, hash: "" };
  globalThis.CustomEvent ??= class CustomEvent {
    constructor(type, init) {
      this.type = type;
      this.detail = init?.detail;
    }
  };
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
    focused: null,
    get activeElement() {
      const at = this.focused;
      return at && at.isConnected && !at.disabled ? at : this.body;
    },
    set activeElement(node) {
      this.focused = node;
    },
    createElement: (tag) => new FakeElement(tag),
    addEventListener(type, listener) {
      documentListeners.set(type, [...(documentListeners.get(type) ?? []), listener]);
    },
    removeEventListener(type, listener) {
      documentListeners.set(type, (documentListeners.get(type) ?? []).filter((l) => l !== listener));
    },
  };
  globalThis.document.body = new FakeElement("body");
  const fire = (type) => {
    for (const listener of listeners.get(type) ?? []) {
      listener();
    }
  };
  fire.document = (type, event) => {
    for (const listener of documentListeners.get(type) ?? []) {
      listener(event);
    }
  };
  return fire;
}

/**
 * Answers `invoke` from one function per command; a command without one fails.
 * @param {Record<string, (args?: any) => unknown>} commands
 */
export function answering(commands) {
  return async (command, args) => {
    if (!commands[command]) {
      throw new Error(`sem resposta para ${command}`);
    }
    return commands[command](args);
  };
}

/** Lets pending promises and timers of up to `ms` run. */
export function settle(ms = 0) {
  return new Promise((resolve) => setTimeout(resolve, ms));
}
