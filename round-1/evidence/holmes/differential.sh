#!/bin/sh
# Holmes differential: normalized-SDL digest per tracked GraphQL file, base binary vs head binary.
# usage: differential.sh WORKTREE   (run from a scratch directory; the CLI writes receipts to the cwd)
T="$1"
HEAD_BIN="$T/target/debug/wesley"
BASE_BIN="$T/target/holmes-base/target/debug/wesley"
same=0; both_refuse=0; differ=0; total=0
for f in $(git -C "$T" ls-files '*.graphql' | grep -v '\.normalized\.graphql$'); do
  total=$((total+1))
  b=$("$BASE_BIN" --human normalize-sdl --hash --schema "$T/$f" 2>/dev/null); bs=$?
  h=$("$HEAD_BIN" --human normalize-sdl --hash --schema "$T/$f" 2>/dev/null); hs=$?
  has_schema=$(grep -c -E '^[[:space:]]*(extend[[:space:]]+)?schema([[:space:]@{]|$)' "$T/$f")
  if [ $bs -ne 0 ] && [ $hs -ne 0 ]; then both_refuse=$((both_refuse+1)); tag=BOTH_REFUSE
  elif [ "$b" = "$h" ] && [ $bs -eq $hs ]; then same=$((same+1)); tag=SAME
  else differ=$((differ+1)); tag=DIFFER; fi
  echo "$tag schema_lines=$has_schema base_exit=$bs head_exit=$hs $f base=$b head=$h"
done
echo "TOTAL $total SAME $same BOTH_REFUSE $both_refuse DIFFER $differ"
