#!/bin/bash
# Wait (up to ~9.5 minutes) for E4's result file, then print it. Reads only.
for i in $(seq 1 114); do
  if [ -f https://github.com/flyingrobots/wesley/blob/baker-street/pr-1130/round-3/evidence/holmes/e4/result.txt ]; then
    cat https://github.com/flyingrobots/wesley/blob/baker-street/pr-1130/round-3/evidence/holmes/e4/result.txt
    exit 0
  fi
  sleep 5
done
echo "still running"
