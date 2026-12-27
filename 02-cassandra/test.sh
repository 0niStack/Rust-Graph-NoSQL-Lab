#!/usr/bin/env bash
set -e
API=${API:-http://localhost:8081}
echo "== health"; curl -s $API/health; echo
for k in login view_page add_to_cart checkout; do
  curl -s -X POST $API/events -H 'content-type: application/json' \
    -d "{\"user_id\":\"alice\",\"kind\":\"$k\",\"payload\":\"demo\"}"; echo
done
curl -s -X POST $API/events -H 'content-type: application/json' -d '{"user_id":"bob","kind":"login"}'; echo
echo "== alice's events (newest first)"; curl -s "$API/events/alice?limit=10"; echo
echo "== bob's events";                   curl -s $API/events/bob; echo
