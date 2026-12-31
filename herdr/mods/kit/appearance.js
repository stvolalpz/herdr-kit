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

const priority = { antigravity: 0, claude: 1, codex: 2 };
export const tabs = agents => [...agents].sort((a, b) => (priority[a.id] ?? 3) - (priority[b.id] ?? 3));
