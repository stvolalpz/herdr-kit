import { expect, test } from "bun:test";
import { palette, pinPicker, keepPicker } from "../herdr/mods/kit/appearance.js";
import { tabs } from "../herdr/mods/kit/agents.js";
import { plan, PAD } from "../herdr/mods/kit/feed.js";

test("Velvet keeps semantic colors and leaves light themes alone", () => {
  const light = { background: "#ffffff" };
  expect(palette(light)).toBe(light);
  expect(palette({ background: "#101010ff", ansi1: "#cc3333" })).toMatchObject({ velvet: true, ansi1: "#cc3333" });
});

test("the first message starts at the normal feed inset", () => {
  const first = plan([{ id: "a" }], { shown: 1, tail: 0, height: () => 90 }).body[0];
  expect(first.top).toBe(PAD.top);
});

test("agent tabs keep other installed agents in catalog order without inventing missing ones", () => {
  const agents = ["z", "codex", "claude", "antigravity", "a"].map(id => ({ id }));
  expect(tabs(agents).map(a => a.id)).toEqual(["antigravity", "claude", "codex", "z", "a"]);
  expect(tabs(agents.slice(0, 2))).toEqual([agents[1], agents[0]]);
});

test("only a roomy picker can pin its controls without hiding the models", () => {
  expect(pinPicker(374, 600, 3, 5, 2)).toBe(true);
  expect(pinPicker(340, 600, 3, 5, 2)).toBe(false);
  expect(pinPicker(374, 500, 3, 5, 2)).toBe(false);
  expect(pinPicker(374, 600, 6, 5, 2)).toBe(false);
  expect(keepPicker({ efforts: ["high"] }, false)).toBe(true);
  expect(keepPicker({}, true)).toBe(true);
  expect(keepPicker({}, false)).toBe(false);
});
