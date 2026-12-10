# Front-office probe: Prettier on crates/wesley-core/README.md at e909533f

- Input: `git show e909533f:crates/wesley-core/README.md > README.head.md`
- Command (cwd: a detached scratch worktree at e909533f): `<repo>/node_modules/.bin/prettier --config <repo>/.prettierrc.json --stdin-filepath crates/wesley-core/README.md < README.head.md > README.prettier.md`
- Prettier 3.10.1 (the repository's pinned devDependency). Exit 0 (formatting to stdout).
- `diff README.head.md README.prettier.md > prettier.diff`: Prettier narrows the second column of Table 1 by two characters, because the PR replaced its widest cell.
- CI corroboration: run 48458881142 ("Repository Hygiene - Preflight") at head e909533f failed with "Prettier check failed" on crates/wesley-core/README.md (hygiene-48458881142-failed.log). The same workflow passed on main at 4a9b8a91.
