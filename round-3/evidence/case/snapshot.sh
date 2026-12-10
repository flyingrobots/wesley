#!/bin/bash
# Snapshot the mutable GitHub sources for case wesley-pr1130-r6 (round 3, head fe7807f0).
# Read-only against GitHub; writes only under the case's evidence/case/source. Deletes nothing.
set -euo pipefail
export HOME=~ XDG_CONFIG_HOME=~/.config XDG_STATE_HOME=~/.local/state GH_CONFIG_DIR=~/.config/gh
out=~/.local/state/baker-street/cases/wesley-pr1130-r6/evidence/case/source
repo=flyingrobots/wesley
mkdir -p "$out"
date -u +%Y-%m-%dT%H:%M:%SZ > "$out/retrieved-at.txt"
gh pr view 1130 --repo "$repo" --json number,title,author,headRefName,headRefOid,baseRefName,baseRefOid,isDraft,state,mergeable,updatedAt,closingIssuesReferences > "$out/pr-1130-meta.json"
gh pr view 1130 --repo "$repo" --json body --jq .body > "$out/pr-1130-body.md"
gh pr diff 1130 --repo "$repo" > "$out/pr-1130.diff"
gh pr checks 1130 --repo "$repo" > "$out/pr-1130-checks.txt" || true
gh issue view 1120 --repo "$repo" --json number,title,body,state,labels > "$out/issue-1120.json"
gh issue view 1131 --repo "$repo" --json number,title,body,state,labels > "$out/issue-1131.json"
gh issue view 1136 --repo "$repo" --json number,title,body,state,labels > "$out/issue-1136.json"
gh issue view 1142 --repo "$repo" --json number,title,body,state,labels > "$out/issue-1142.json"
gh api "repos/$repo/issues/comments/7579551381" --jq .body > "$out/pr-1130-author-comment-7579551381.md"
gh api "repos/$repo/issues/comments/7577257229" --jq .body > "$out/pr-1130-case-comment-before-r3.md"
gh api "repos/$repo/issues/1130/comments" --paginate --jq '.[] | {id, user: .user.login, created_at, updated_at, html_url}' > "$out/pr-1130-comment-index.jsonl"
git -C ~/git/wesley fetch origin
git -C ~/git/wesley merge-base origin/main fe7807f09dfb15ae34a480688380563884142876 > "$out/merge-base.txt"
git -C ~/git/wesley rev-parse origin/main > "$out/origin-main.txt"
git -C ~/git/wesley diff 9d739797cc3ad0f8ab603abc8055494f3a407575 fe7807f09dfb15ae34a480688380563884142876 --stat > "$out/delta-9d739797-fe7807f0.stat"
git -C ~/git/wesley show origin/baker-street/pr-1130:round-2/case.md > "$out/prior-round-2-case.md"
cd "$out"
shasum -a 256 *.txt *.json *.md *.diff *.jsonl *.stat > SHA256SUMS
