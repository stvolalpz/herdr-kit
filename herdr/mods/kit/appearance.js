// The terminal, syntax highlighting and status colours stay with the user's theme.
export function palette(t) {
  const rgb = /^#([\da-f]{2})([\da-f]{2})([\da-f]{2})/i.exec(t.background);
  if (!rgb || 3 * parseInt(rgb[1], 16) + 6 * parseInt(rgb[2], 16) + parseInt(rgb[3], 16) >= 1280) return t;
  return {
    ...t, velvet: true, chrome: "#100e11", background: "#19161b", surface: "#1b171c",
    raised: "#2c252c", popover: "#282229", hover: "#393038", selected: "#512535",
    border: "#46383f", input: "#ff88a1", accent: "#ff6889", foreground: "#f9f2f4",
    muted: "#ccbdc6", dim: "#b5a5ae",
  };
}

export const artWidth = (width = 0, height = 0) => Math.max(0, Math.min(560, width, height * 0.62));

// With many agents or custom effort levels the entire menu must scroll.
export const pinPicker = (width, height, agents, efforts, speeds) =>
  width >= 370 && height >= 570 && agents <= 3 && efforts <= 5 && speeds <= 2;
export const keepPicker = (model, acp) => Boolean(model.efforts?.length || model.speeds?.length || acp);
