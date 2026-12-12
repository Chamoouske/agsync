import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { test } from "node:test";

const css = readFileSync(new URL("./style.css", import.meta.url), "utf8");

const tokensOf = (block) => Object.fromEntries([...block.matchAll(/(--[\w-]+):\s*([^;]+);/g)].map((m) => [m[1], m[2].trim()]));

const light = tokensOf(css.match(/^:root\s*\{([^}]*)\}/m)[1]);
const dark = { ...light, ...tokensOf(css.match(/prefers-color-scheme:\s*dark\)\s*\{\s*:root\s*\{([^}]*)\}/)[1]) };

const channel = (hex) => {
  const c = parseInt(hex, 16) / 255;
  return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
};

const luminance = (color) => {
  const hex = color.replace("#", "");
  return 0.2126 * channel(hex.slice(0, 2)) + 0.7152 * channel(hex.slice(2, 4)) + 0.0722 * channel(hex.slice(4, 6));
};

const contrast = (a, b) => {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (hi + 0.05) / (lo + 0.05);
};

const rules = [...css.matchAll(/([^{}]+)\{([^{}]*)\}/g)].map((m) => ({ selector: m[1].trim(), body: m[2] }));
const fieldRules = rules.filter((r) => /(^|[\s,])input\b/.test(r.selector) && !/::placeholder/.test(r.selector));

test("the contrast formula matches the WCAG reference values", () => {
  assert.equal(contrast("#000000", "#ffffff"), 21);
  assert.equal(contrast("#ffffff", "#ffffff"), 1);
  assert.equal(contrast("#767676", "#ffffff").toFixed(2), "4.54");
});

test("the field border token keeps 3:1 against every surface a field sits on, in both themes", () => {
  for (const [theme, tokens] of [["light", light], ["dark", dark]]) {
    assert.ok(tokens["--field-line"], `${theme} theme defines --field-line`);
    for (const surface of ["--bg", "--side"]) {
      const ratio = contrast(tokens["--field-line"], tokens[surface]);
      assert.ok(ratio >= 3, `${theme}: --field-line on ${surface} is ${ratio.toFixed(2)}:1`);
    }
  }
});

test("text and password fields draw their border from the token", () => {
  for (const type of ["text", "password"]) {
    const rule = fieldRules.find((r) => r.selector.includes(`input[type="${type}"]`) && /border:/.test(r.body));
    assert.ok(rule, `a rule sets the border of input[type="${type}"]`);
    assert.match(rule.body, /border:\s*1px solid var\(--field-line\)/);
  }
});

test("no field rule sets a fixed border color", () => {
  for (const rule of fieldRules) {
    for (const decl of rule.body.match(/border(-color)?\s*:[^;]+/g) ?? []) {
      assert.doesNotMatch(decl, /#[0-9a-f]{3,8}\b|rgb|hsl/i, `${rule.selector} { ${decl} }`);
    }
  }
});

const darkOwn = tokensOf(css.match(/prefers-color-scheme:\s*dark\)\s*\{\s*:root\s*\{([^}]*)\}/)[1]);

test("the dark theme declares its own field border instead of inheriting the light one", () => {
  assert.ok(darkOwn["--field-line"], "dark :root block declares --field-line");
  assert.notEqual(darkOwn["--field-line"], light["--field-line"]);
  assert.ok(darkOwn["--bg"] && darkOwn["--side"], "dark :root block declares both surfaces");
});

test("the token is declared exactly once per theme and is a plain hex color", () => {
  assert.equal(css.match(/--field-line\s*:/g).length, 2);
  for (const tokens of [light, darkOwn]) assert.match(tokens["--field-line"], /^#[0-9a-f]{6}$/i);
});

test("the field border is also visibly stronger than the decorative --line token", () => {
  for (const [theme, tokens] of [["light", light], ["dark", dark]]) {
    assert.ok(contrast(tokens["--field-line"], tokens["--bg"]) > contrast(tokens["--line"], tokens["--bg"]), theme);
  }
});

test("every text-like input created by the UI scripts is styled by a field rule", () => {
  const dir = new URL("./", import.meta.url);
  const created = new Set();
  for (const name of readdirSync(dir)) {
    if (!name.endsWith(".js") || name.endsWith(".test.js")) continue;
    const source = readFileSync(new URL(name, dir), "utf8");
    for (const [call] of source.matchAll(/el\("input",[^\n]*/g)) created.add(call.match(/type:\s*"([a-z]+)"/)?.[1] ?? "text");
  }
  const notFields = new Set(["checkbox", "button", "radio"]);
  assert.ok(created.has("text") && created.has("password"), "scan found the known text and password inputs");
  for (const type of created) {
    if (notFields.has(type)) continue;
    assert.ok(
      fieldRules.some((r) => r.selector.includes(`input[type="${type}"]`) && /border:\s*1px solid var\(--field-line\)/.test(r.body)),
      `input type ${type} has a field-line border rule`,
    );
  }
});

test("the field keeps the --bg background the contrast was computed against", () => {
  const rule = fieldRules.find((r) => r.selector.includes('input[type="text"]') && /border:/.test(r.body));
  assert.match(rule.body, /background:\s*var\(--bg\)/);
});

test("the invalid state only recolors the border through a token", () => {
  const rule = fieldRules.find((r) => r.selector.includes('aria-invalid'));
  assert.match(rule.body, /border-color:\s*var\(--bad\)/);
});

test("no UI script paints a fixed border color inline", () => {
  const dir = new URL("./", import.meta.url);
  for (const name of readdirSync(dir)) {
    if (!name.endsWith(".js") || name.endsWith(".test.js")) continue;
    const source = readFileSync(new URL(name, dir), "utf8");
    for (const decl of source.match(/(style\.border\w*|borderColor|border(-color)?\s*:)[^;\n]*/g) ?? []) {
      assert.doesNotMatch(decl, /#[0-9a-f]{3,8}\b|rgb|hsl/i, `${name}: ${decl}`);
    }
  }
});
