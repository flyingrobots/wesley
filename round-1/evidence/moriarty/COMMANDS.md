# Commands run by Moriarty (case wesley-pr1130-r1)

All commands ran with `bash` from the case directory unless a script changes directory.
`<case>` is the case directory; `<repo>` is the owner's checkout (used only as the Git object
store for `git worktree add --detach` and for the mutant runner's `git archive`).
Toolchain: cargo 1.100.1 (3acc79c0c 2026-11-05) (Homebrew), rustc 1.100.1 (20ddd0171 2026-11-25) (Homebrew), macOS Darwin 25.6.0.

| Attempt | Command | Transcript | Exit |
| --- | --- | --- | --- |
| M-A-1 (head) | `bash evidence/moriarty/scripts/probe_package.sh <case> tree-moriarty head` | `transcripts/A1-head-package.txt` | script 0; every inner command 0 |
| M-A-1 (base control) | `git -C <repo> worktree add --detach <case>/tree-moriarty-base 713a6cd0eee2cf7679d3d77de7baad80008f1822`, then `bash evidence/moriarty/scripts/probe_package.sh <case> tree-moriarty-base base` | `transcripts/A1-base-package.txt` | script 0; package 0; every `cargo test`/`clippy` in the unpacked archive 101 |
| M-A-2, M-A-4 | `bash evidence/moriarty/scripts/make_mutants.sh <case>`, then `RUN_MUTANT=<baker-street>/scripts/run_mutant.py bash evidence/moriarty/scripts/run_mutants.sh <case> <repo>` | `mutants/results/<record>/` | see each `result.json` |
| M-A-4 rerun | `RUN_MUTANT=... bash evidence/moriarty/scripts/rerun_schema_mutant.sh <case> <repo>` | `mutants/results/schema-rerun/` | trial exit 101 |
| M-A-3 | `bash evidence/moriarty/scripts/probe_workspace_lists.sh <case>` | `transcripts/A3-workspace-lists.txt` | 0 |
| M-A-5 | `bash evidence/moriarty/scripts/probe_merge_1114.sh <case> <repo>` | `transcripts/A5-merge-1114.txt` | every inner command 0 |
| M-A-6 | `bash evidence/moriarty/scripts/probe_head_gates.sh <case>` | `transcripts/A6-head-gates.txt` | every inner command 0 |
| M-A-7 | inline `cargo tree` commands, written in the transcript | `transcripts/A7-unused-dev-dependency.txt` | 0 |

Transcripts had the case directory prefix removed after the run, and `Compiling`/`Downloaded` lines filtered.
Source searches (M-A-8) were `git grep` commands in `tree-moriarty` and `tree-base`; their patterns are quoted in MORIARTY.md.
