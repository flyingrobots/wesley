#!/bin/bash
# Front office, case wesley-pr1130-r6: file round 3's reports to the evidence branch
# baker-street/pr-1130 of flyingrobots/wesley and post the case comment, one filing at a time.
# Pass --dry-run as the first argument to rehearse. Build outputs are excluded. Deletes nothing.
set -euo pipefail
export HOME=~ XDG_CONFIG_HOME=~/.config XDG_STATE_HOME=~/.local/state GH_CONFIG_DIR=~/.config/gh
C=~/.local/state/baker-street/cases/wesley-pr1130-r6
H=fe7807f09dfb15ae34a480688380563884142876
DRY=${1:-}
cd ~/.claude/skills/baker-street || exit 1
F() { python3.12 scripts/file_report.py --repo flyingrobots/wesley --pr 1130 --round 3 --head "$H" \
  --who "Claude (Opus 5.5)" --why "Round 3 review at the head" --trailer "Agent-Tool: claude-code" \
  --exclude 'target*' --exclude 'tmp' --exclude 'fair*' --exclude 'copy' --exclude 'work' --exclude 'scratch' --exclude '*.tar' --exclude 'source.git' $DRY "$@"; }
F --role holmes --archive-only --report "$C/holmes/HOLMES.md" --evidence "$C/holmes/evidence"
F --role watson --archive-only --label first --report "$C/watson/WATSON_FIRST.md"
F --role moriarty --archive-only --report "$C/moriarty/MORIARTY.md" --evidence "$C/moriarty/evidence"
F --role blind_pass --archive-only --report "$C/blind_pass/BLIND_PASS.md" --evidence "$C/blind_pass/evidence"
F --role watson --archive-only --label repairs --report "$C/watson/WATSON_REPAIRS.md"
F --role checker --archive-only --report "$C/checker/DECISION_CHECK.md"
F --role checker --archive-only --label recheck --report "$C/checker/DECISION_RECHECK.md"
F --role checker --archive-only --label recheck-2 --report "$C/checker/DECISION_RECHECK_2.md"
F --role case --archive-only --report "$C/papers/CASE_FILE.md" --evidence "$C/front"
F --role report --case-post "$C/front/case-post.json" --report "$C/front/current-findings.md" \
  --tldr "CHANGES_REQUIRED at fe7807f0: four LOW repairs inside the PR (F-9 docs claim, F-12 scratch removal via Drop, F-13 unverified tar/cargo in tests, F-18 stringified errors). Round 2's F-4, F-5 and F-6 verified. CI green. F-15 (stale body) is required with them. Next: repairs R-1, R-2, R-4, R-5, then the body (R-3), then a new round."
