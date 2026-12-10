#!/usr/bin/env bash
# Usage: make_mutants.sh <case-dir>. Writes patches and mutant records under evidence/moriarty/mutants.
set -euo pipefail
CASE="${1:?case dir}"
cd "$CASE" || exit 1
[ -d tree-moriarty ] || exit 1
T=tree-moriarty; W=scratch/moriarty/mutant-build; M=evidence/moriarty/mutants
mkdir -p "$W" "$M"
mk() { # name file python-edit
  local name="$1" file="$2" edit="$3"
  cp "$T/$file" "$W/$name.orig"; cp "$T/$file" "$W/$name.new"
  python3.12 -I -c "$edit" "$W/$name.new"
  diff -u --label "a/$file" --label "b/$file" "$W/$name.orig" "$W/$name.new" > "$M/$name.patch" || true
  test -s "$M/$name.patch"
}
mk packaged-test-includes-repository-schema crates/wesley-cli-canon/tests/canon_vectors.rs '
import sys;p=sys.argv[1];s=open(p).read()
a="const QW_CANON_SHA256: &str = include_str!(\"fixtures/qw.canon.sha256\");\n"
assert s.count(a)==1
s=s.replace(a,a+"const _ESCAPES_THE_CRATE: &str = include_str!(\"../../../schemas/wesley-cli-canon-v1.schema.json\");\n");open(p,"w").write(s)'
mk schema-demands-absent-property schemas/wesley-cli-canon-v1.schema.json '
import sys;p=sys.argv[1];s=open(p).read()
a="\"required\": [\"format\", \"profile\", \"tool\", \"commands\", \"results\", \"types\"],"
assert s.count(a)==1
s=s.replace(a,"\"required\": [\"format\", \"profile\", \"tool\", \"commands\", \"results\", \"types\", \"moriartyAbsent\"],");open(p,"w").write(s)'
mk moved-digest-fixture-altered crates/wesley-cli-canon/tests/fixtures/qw.canon.sha256 '
import sys;p=sys.argv[1];s=open(p).read()
assert s.endswith("5c\n"); s=s[:-3]+"5d\n";open(p,"w").write(s)'
rec() { # record-name mutant-name expected cmd-json
python3.12 -I - "$M/$1.json" "$2" "$M/$2.patch" "$3" "$4" <<'PY'
import sys,json,hashlib
f,name,patch,exp,cmd=sys.argv[1:6]
json.dump({"name":name,"base_head":"368222116b7b24a063089b1fa5df9f7753a4cd73",
 "patch":{"path":patch.rsplit("/",1)[1],"sha256":hashlib.sha256(open(patch,"rb").read()).hexdigest()},
 "command":json.loads(cmd),"expected_red":exp},open(f,"w"),indent=2)
PY
}
WS='["env","CARGO_TERM_COLOR=never","cargo","test","-p","wesley-cli-canon","--locked"]'
rec escape-workspace packaged-test-includes-repository-schema "A workspace gate reports that a packaged test target of wesley-cli-canon reads a file outside the crate directory (PR invariant: every file a packaged target reads at compile time is inside the package)." "$WS"
rec escape-archive packaged-test-includes-repository-schema "cargo test in the unpacked archive fails with: couldn't read .../schemas/wesley-cli-canon-v1.schema.json (the acceptance command detects the violation)." '["bash","-c","exec bash \"$MORIARTY_SCRIPTS/archive_test_in_copy.sh\" \"$MORIARTY_UNPACK\""]'
rec schema schema-demands-absent-property "qw_canon_fixture_validates_against_draft_2020_12_schema fails with a schema validation message naming the missing required property moriartyAbsent." "$WS"
rec digest moved-digest-fixture-altered "qw_canon_fixture_decodes_canonicalizes_and_matches_golden_sha256 fails on assert_eq of the fingerprint against the altered digest." "$WS"
