#!/bin/bash
# Checks an image the way it is used: `scripts/check_docker_image.sh <image>`.
# Read-only root, no capabilities, data in a volume that survives a new container.
set -euo pipefail

image=$1
name=hyperspace-check-$$
key=$(openssl rand -hex 16)
trap 'docker rm -f "$name" >/dev/null 2>&1 || true; docker volume rm "$name" >/dev/null 2>&1 || true' EXIT

fail() {
    echo "❌ $1"
    docker logs "$name" 2>&1 | tail -50
    exit 1
}

start() {
    docker run -d --name "$name" --read-only --tmpfs /tmp --cap-drop ALL \
        --security-opt no-new-privileges -v "$name:/app/data" -p 127.0.0.1::50050 \
        -e HYPERSPACE_API_KEY="$key" "$image" >/dev/null
    address=http://$(docker port "$name" 50050/tcp)
    for _ in $(seq 60); do
        curl -fs "$address/health" >/dev/null && return
        sleep 1
    done
    fail "the server does not answer"
}

request() {
    curl -fsS -X "$1" "$address$2" -H "x-api-key: $key" -H 'Content-Type: application/json' -d "${3:-}" ||
        fail "$1 $2"
}

start
[ "$(docker exec "$name" id -u)" != 0 ] || fail "the server runs as root"
status=$(curl -s -o /dev/null -w '%{http_code}' "$address/api/collections")
[ "$status" = 401 ] || fail "a request without a key got $status"
curl -fs "$address/" | grep -q '<div id="root">' || fail "the dashboard is missing"

request POST /api/collections '{"name":"check","dimension":4,"metric":"cosine"}' >/dev/null
request POST /api/collections/check/insert '{"id":7,"vector":[1,2,3,4],"metadata":{"a":"b"}}' >/dev/null
request POST /api/collections/check/search '{"vector":[1,2,3,4],"top_k":1}' | grep -q '"id":7' || fail "search"
docker exec "$name" sh -c "$(docker inspect -f '{{index .Config.Healthcheck.Test 1}}' "$image")" >/dev/null ||
    fail "the health check"

docker stop -t 60 "$name" >/dev/null
[ "$(docker inspect -f '{{.State.ExitCode}}' "$name")" = 0 ] || fail "the server did not stop by itself"
docker rm "$name" >/dev/null

start
request POST /api/collections/check/search '{"vector":[1,2,3,4],"top_k":1}' | grep -q '"id":7' || fail "data after a restart"
echo "✅ $image"
