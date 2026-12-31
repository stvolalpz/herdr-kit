import { div, image } from "gpui-kit";
import { reducedMotion } from "./motion.js";

const art = name => image("mods/kit/" + name + ".png");

// A single backdrop below both pages. The native renderer moves the layers
// without JS timers, chat redraws or work proportional to conversation length.
export function scene(width, height, w, paused) {
  const layer = div().absolute().inset_0().overflow_hidden();
  if (!width || !height) return layer;
  // Images preserve aspect ratio. Cover the pane even in a tall window.
  const sky = Math.max(width, height * 16 / 11);
  layer.child(art("dusk").absolute().left((width - sky) / 2).top(0).w(sky).h(sky * 11 / 16));
  if (!w) return layer;
  const moving = !paused && !reducedMotion();
  const loop = (el, prop, from, to, period) => moving ? el.loop(prop, { from, to, period, easing: "ease-in-out" }) : el;
  const beat = 2400, top = 8, center = (width - w) / 2;
  const ring = art("orbit").id("kit-orbit").absolute().left(center).top(top)
    .w(w).h(w * 4 / 7).opacity(0.85);
  layer.child(loop(ring, "opacity", 0.65, 1, 3800));
  // Animate only the local offset. Absolute loop coordinates are physical
  // pixels, whereas the static anchor follows the window's zoom.
  const heart = div().absolute().left(width / 2 - w / 4).top(top + w / 28).size(w / 2);
  for (const name of ["left", "right"]) {
    const half = art(name).id("kit-beat-" + name).absolute().left(0).top(0)
      .w(w / 2).h(w / 2).opacity(0.92);
    loop(half, "left", 0, name === "left" ? -3 : 3, beat);
    heart.child(loop(half, "opacity", 0.76, 1, beat));
  }
  return layer.child(heart);
}
