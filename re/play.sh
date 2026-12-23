#!/usr/bin/env bash
# Test the real client: play.sh OUT_DIR NAME [more client options]. Starts a server of its own.
# SEED='{"job":0,"gold":5000}' gives it a character to begin with (see crates/dfo-server/examples/seed.rs).
set -u
cd "$(dirname "$0")/.."
out=$1; name=$2; shift 2
port=${PORT:-7099}
mkdir -p "$out"; rm -f "$out"/*.png "$out"/test.sqlite*
godot=tools/godot/Godot_v4.7.2-stable_win64_console.exe
[ -d client/.godot ] || $godot --headless --path client --import > "$out/import.log" 2>&1
$godot --headless --path client -s "$(pwd -W 2>/dev/null || pwd)/re/check.gd" > "$out/check.log" 2>&1 || { grep -A1 "SCRIPT ERROR\|does not" "$out/check.log"; exit 1; }
abs() { (cd "$1" && (pwd -W 2>/dev/null || pwd)); }
[ -n "${SEED:-}" ] && { cargo run -q --release -p dfo-server --example seed -- "$out/test.sqlite" "$name" "bot password" "$SEED" || exit 1; }
"${BIN:-target/release}/dfo-server" --client client/game --content content ${MORE:+--content "$MORE"} \
    --database "$(abs "$out")/test.sqlite" --listen 127.0.0.1:$port > "$out/server.log" 2>&1 &
server=$!
trap 'kill $server 2>/dev/null' EXIT
for _ in $(seq 60); do grep -q listening "$out/server.log" && break; sleep 0.5; done
# Off the screen and silent, not to disturb whoever is at the computer.
timeout ${LIMIT:-460} $godot --path client --position -4000,200 --audio-driver Dummy -- \
    --server 127.0.0.1:$port --bot "$name" --shots "$(abs "$out")" "$@" > "$out/client.log" 2>&1
code=$?
grep -v '^$' "$out/client.log" | grep -v "BUG: Unref\|string_name.cpp\|Invalid comment\|maybe_update" | tail -${LINES_SHOWN:-60} | cut -c1-240
echo "exit $code"; tail -5 "$out/server.log"; ls "$out"/*.png 2>/dev/null | xargs -n1 basename | head -60 | tr '\n' ' '
