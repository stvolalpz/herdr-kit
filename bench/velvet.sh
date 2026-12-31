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
herdr-app do kit.go-2
look reply 2
over 600 400
xdotool click --repeat 6 --delay 100 4
look earlier
herdr-app do kit.changes
look changes
theme light
look light
