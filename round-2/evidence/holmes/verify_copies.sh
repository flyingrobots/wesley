#!/bin/bash
# Compare each blob of a commit with the file in a case export.
cd ~/git/wesley
CASE=$TMPDIR/…
check() {
  local commit=$1 dir=$2 n=0 bad=0
  while read -r mode type sha path; do
    [ "$type" = blob ] || continue
    n=$((n+1))
    h=$(git hash-object "$CASE/$dir/$path" 2>/dev/null)
    if [ "$h" != "$sha" ]; then bad=$((bad+1)); echo "MISMATCH $dir $path"; fi
  done < <(git ls-tree -r "$commit")
  echo "$dir vs $commit: $n blobs, $bad mismatches, files on disk: $(cd "$CASE/$dir" && find . -type f | wc -l)"
}
check cc534ef055ec2943859daf76975267b370be873e copy
check 7d7e6ad36c3dda8dc49eabfae3a5340c3c59a2c3 prior-copy
