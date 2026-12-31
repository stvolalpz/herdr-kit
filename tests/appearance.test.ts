import { expect, test } from "bun:test";
import { palette, artWidth, tabs } from "../herdr/mods/kit/appearance.js";
import { plan } from "../herdr/mods/kit/feed.js";

test("Velvet keeps semantic colors and leaves light themes alone", () => {
  const light = { background: "#ffffff" };
  expect(palette(light)).toBe(light);
  expect(palette({ background: "#101010ff", ansi1: "#cc3333" })).toMatchObject({ velvet: true, ansi1: "#cc3333" });
});

test("the heart fits the viewport and its space is part of the scroll plan", () => {
  expect(artWidth(600, 0)).toBe(0);
  expect(artWidth(240, 900)).toBe(240);
  expect(artWidth(1800, 1200)).toBe(560);
  const first = (top: number) => plan([{ id: "a" }], { shown: 1, tail: 0, height: () => 90, top }).body[0].top;
  expect(first(240) - first(26)).toBe(214);
});

test("agent tabs keep other installed agents in catalog order without inventing missing ones", () => {
  const agents = ["z", "codex", "claude", "antigravity", "a"].map(id => ({ id }));
  expect(tabs(agents).map(a => a.id)).toEqual(["antigravity", "claude", "codex", "z", "a"]);
  expect(tabs(agents.slice(0, 2))).toEqual([agents[1], agents[0]]);
});
