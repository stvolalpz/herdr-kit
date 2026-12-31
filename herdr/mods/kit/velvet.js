import { div, image } from "gpui-kit";
import { reducedMotion } from "./motion.js";

const art = name => image("mods/kit/" + name + ".png");

// A single backdrop below both pages. The native renderer moves the layers
// without JS timers, chat redraws or work proportional to conversation length.
export function scene(width, height, w, paused) {
  const layer = div().absolute().inset_0().overflow_hidden();
  if (!width || !height) return layer;
  layer.child(art("dusk").absolute().left(0).top(0).w(width).h(height));
  if (!w) return layer;
  const moving = !paused && !reducedMotion();
  const loop = (el, prop, from, to, period) => moving ? el.loop(prop, { from, to, period, easing: "ease-in-out" }) : el;
  const top = 8, center = (width - w) / 2;
  const ring = art("orbit").id("kit-orbit").absolute().left(center).top(top)
    .w(w).h(w * 4 / 7).opacity(0.85);
  layer.child(loop(ring, "opacity", 0.65, 1, 3800));
  for (const name of ["left", "right"]) {
    const x = width / 2 - w / 4, y = top + w / 28;
    const half = art(name).id("kit-beat-" + name).absolute().left(x).top(y)
      .w(w / 2).h(w / 2).opacity(0.92);
    loop(half, "left", x, x + (name === "left" ? -3 : 3), 2400);
    layer.child(loop(half, "opacity", 0.76, 1, 2400));
  }
  return layer;
}
