#!/usr/bin/env bash
set -e
API=${API:-http://localhost:8080}
echo "== health";   curl -s $API/health; echo
echo "== seed";     curl -s -X POST $API/seed; echo
echo "== add Frank"; curl -s -X POST $API/people -H 'content-type: application/json' -d '{"name":"Frank","city":"Kampot"}'; echo
echo "== Frank <-> Eve"; curl -s -X POST $API/friendships -H 'content-type: application/json' -d '{"from":"Frank","to":"Eve"}'; echo
echo "== Alice's friends";          curl -s $API/people/Alice/friends; echo
echo "== Alice's recommendations";  curl -s $API/people/Alice/recommendations; echo
