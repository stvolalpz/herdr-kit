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
at 1065 27
look paused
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
