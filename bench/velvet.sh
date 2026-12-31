# Run inside the demo container with bench/bench do, after bench/bench demo.
set -e
test -f /.dockerenv && test "$DISPLAY" = :7 || exit 1
theme dark
look fresh
herdr-app do kit.go-1
look thread 2
herdr-app do kit.new
sleep 1
say /model
key Return
look picker 2
key Escape
at 800 387
look mouse
# The picker starts above the composer. Pick Sonnet and then High without
# reopening the menu. Verify the chosen pair survives closing and reopening.
at 622 240
look model
at 672 357
look effort
at 800 387
look reopened
at 617 167
look agent 2
key Escape
# Compare just the heart, excluding the blinking caret and the title bar.
beat() { import -window root -crop 480x300+970+160 +repage -depth 8 rgb:- | sha256sum; }
over 980 360
beat
sleep 0.8
beat
at 1065 27
over 980 360
look paused
beat
sleep 0.8
beat
look still
at 1087 27
look hidden
at 1087 27
at 1065 27
at 60 730
look limits
key Escape
herdr-app do kit.go-2
look reply 2
over 600 400
xdotool click --repeat 6 --delay 100 4
look earlier
herdr-app do kit.changes
look changes
at 1250 27
look terminal
at 1119 27
look files
bun /repo/bench/demo.ts --scroll
sleep 1
herdr-app do kit.go-1
look long 2
over 600 400
xdotool click --repeat 12 --delay 100 4
look scrolled
at 1087 27
look reading-hidden
at 1087 27
look reading-restored
at 800 691
look history-picker
at 790 473
look history-codex 2
key Escape
herdr-app do app.zoom_out
look zoomed 2
herdr-app do app.zoom_in
look zoom-restored 2
theme light
look light
# The final refresh is past the engine's cooldown. Withdraw only the copy of
# the demo CLI created by push.sh in this isolated container.
if [ "${KIT_VELVET:-}" = 1 ] && cmp -s /repo/tests/fake-claude.ts "$HOME/.local/bin/claude"; then
  mv "$HOME/.local/bin/claude" "$HOME/.local/bin/claude.off"
  theme dark
  at 60 730
  look two-plans 3
fi
