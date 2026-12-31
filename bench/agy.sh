#!/bin/sh
# Demo-only CLI. Never reads an account.
if [ "$1" = usage ]; then
  echo '{"command":{"data":{"groups":[{"name":"Gemini Models","buckets":[{"window":"5h","remaining_fraction":0.94},{"window":"weekly","remaining_fraction":0.99}]}]}}}'
else
  exec bun /repo/tests/fake-acp.ts "$@"
fi
