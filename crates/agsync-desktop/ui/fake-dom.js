/**
 * A small DOM for `node --test`: enough of `document`, `window` and elements to build the screens
 * with dom.js, click their buttons and see where the keyboard is. Like a browser, a disabled or
 * detached element cannot hold the focus: it goes to the body. `invoke` answers through a fake
 * Tauri core, one handler per command.
 */
class FakeElement {
  constructor(tagName, doc) {
    this.tagName = tagName.toUpperCase();
    this.ownerDocument = doc;
    this.childNodes = [];
    this.parentNode = null;
    this.attributes = new Map();
    this.listeners = {};
    this.id = "";
    this.className = "";
    this.hidden = false;
    this.tabIndex = -1;
    this.value = "";
    this.style = {};
    this._disabled = false;
  }

  get disabled() {
    return this._disabled;
  }

  set disabled(value) {
    this._disabled = Boolean(value);
  }

  get children() {
    return this.childNodes.filter((n) => n instanceof FakeElement);
  }

  get childElementCount() {
    return this.children.length;
  }

  get textContent() {
    return this.childNodes.map((n) => (n instanceof FakeElement ? n.textContent : n)).join("");
  }

  set textContent(text) {
    this.replaceChildren(String(text ?? ""));
  }

  get isConnected() {
    let node = this;
    while (node.parentNode) {
      node = node.parentNode;
    }
    return node === this.ownerDocument.body;
  }

  append(...nodes) {
    for (const node of nodes) {
      if (node instanceof FakeElement) {
        node.remove();
        node.parentNode = this;
        this.childNodes.push(node);
      } else {
        this.childNodes.push(String(node));
      }
    }
  }

  prepend(...nodes) {
    const rest = this.childNodes;
    this.childNodes = [];
    this.append(...nodes);
    this.childNodes.push(...rest);
  }

  replaceChildren(...nodes) {
    for (const child of this.children) {
      child.parentNode = null;
    }
    this.childNodes = [];
    this.append(...nodes);
  }

  remove() {
    if (this.parentNode) {
      this.parentNode.childNodes = this.parentNode.childNodes.filter((n) => n !== this);
      this.parentNode = null;
    }
  }

  contains(node) {
    for (let n = node; n; n = n.parentNode) {
      if (n === this) {
        return true;
      }
    }
    return false;
  }

  setAttribute(name, value) {
    this.attributes.set(name, String(value));
  }

  getAttribute(name) {
    return this.attributes.has(name) ? this.attributes.get(name) : null;
  }

  hasAttribute(name) {
    return this.attributes.has(name);
  }

  removeAttribute(name) {
    this.attributes.delete(name);
  }

  addEventListener(type, listener) {
    this.listeners[type] = listener;
  }

  removeEventListener(type) {
    delete this.listeners[type];
  }

  matches(selector) {
    if (selector.startsWith("#")) {
      return this.id === selector.slice(1);
    }
    if (selector.startsWith(".")) {
      return this.className.split(" ").includes(selector.slice(1));
    }
    const attr = selector.match(/^\[([\w-]+)\]$/);
    if (attr) {
      return this.hasAttribute(attr[1]);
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

  closest(selector) {
    for (let n = this; n; n = n.parentNode) {
      if (n.matches(selector)) {
        return n;
      }
    }
    return null;
  }

  focus() {
    if (this.isConnected && !this.disabled) {
      this.ownerDocument.focused = this;
    }
  }

  click() {
    if (!this.disabled) {
      this.onclick?.({ preventDefault() {} });
    }
  }
}

/**
 * Puts the fake `document`, `window` and `location` on `globalThis`. `commands` answers `invoke`:
 * a function per command, which may return a promise that never settles to keep a call running.
 * `search` is the query of the page (`?timeout=40` makes `SLOW_MS` 20 ms).
 * @param {{ commands?: Record<string, (args: any) => any>, search?: string }} [options]
 */
export function installFakeDom({ commands = {}, search = "" } = {}) {
  const doc = {
    focused: null,
    createElement: (tag) => new FakeElement(tag, doc),
    get activeElement() {
      const node = doc.focused;
      return node && node.isConnected && !node.disabled ? node : doc.body;
    },
    getElementById: (id) => doc.body.querySelector(`#${id}`),
  };
  doc.body = new FakeElement("body", doc);
  globalThis.document = doc;
  globalThis.location = { search, hash: "" };
  globalThis.CustomEvent ??= class CustomEvent {
    constructor(type, init) {
      this.type = type;
      this.detail = init?.detail;
    }
  };
  globalThis.window = {
    addEventListener() {},
    removeEventListener() {},
    dispatchEvent() {},
    __TAURI__: {
      core: {
        invoke: async (command, args) => {
          if (!commands[command]) {
            throw new Error(`sem resposta para ${command}`);
          }
          return commands[command](args);
        },
      },
    },
  };
  return doc;
}

/** Lets pending promises and zero-delay timers run. */
export function settle(ms = 0) {
  return new Promise((resolve) => setTimeout(resolve, ms));
}
