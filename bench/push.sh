# Inside the container: the mod and the stand-in agents from the repository; the window reloads by itself.
app=~/.config/herdr-app; mkdir -p $app/mods/kit
rsync -a --delete --exclude '*.d.ts' --exclude jsconfig.json /repo/herdr/mods/kit/ $app/mods/kit/
cp /repo/tests/visuals.ts ~/.local/bin/; cp /repo/tests/fake-claude.ts ~/.local/bin/claude; cp /repo/tests/fake-codex.ts ~/.local/bin/codex
if [ "${KIT_VELVET:-}" = 1 ]; then
  cp /repo/bench/agy.sh ~/.local/bin/agy
  chmod +x ~/.local/bin/claude ~/.local/bin/codex ~/.local/bin/agy
  exit 0
fi
for a in opencode gemini dsh; do cp /repo/tests/fake-acp.ts ~/.local/bin/$a; done; chmod +x ~/.local/bin/claude ~/.local/bin/codex ~/.local/bin/opencode ~/.local/bin/gemini ~/.local/bin/dsh
