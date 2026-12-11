import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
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
