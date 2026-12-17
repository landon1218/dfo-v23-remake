#!/usr/bin/env bash
# Every class plays through the first dungeon, side by side. play_all.sh OUT_DIR
cd "$(dirname "$0")/.."
for job in 0 1 2 3 4 5; do
    PORT=$((7100 + job)) LINES_SHOWN=400 bash re/play.sh "$1/job$job" "Tester$job" --job $job > "$1-job$job.txt" 2>&1 &
done
wait
for job in 0 1 2 3 4 5; do
    echo "job $job: $(grep -c '^hurt' "$1-job$job.txt") hits taken; $(grep '^bot:\|^exit' "$1-job$job.txt" | tr '\n' ' ')"
done
