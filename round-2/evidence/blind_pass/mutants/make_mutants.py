"""Apply one named mutant to the head worktree. Usage: make_mutants.py TREE NAME"""
import pathlib, sys
tree = pathlib.Path(sys.argv[1]); name = sys.argv[2]
rc = tree / "xtask/src/release_crates.rs"
def sub(path, old, new):
    t = path.read_text()
    assert t.count(old) == 1, (name, old)
    path.write_text(t.replace(old, new))
IR = '''    PublishCrate {
        name: "wesley-ir",
        path: "crates/wesley-ir",
        dependencies: &[],
    },
'''
CANON = '''    PublishCrate {
        name: "wesley-cli-canon",
        path: "crates/wesley-cli-canon",
        dependencies: &[],
    },
'''
CORE = '''    PublishCrate {
        name: "wesley-core",
        path: "crates/wesley-core",
        dependencies: &["wesley-ir"],
    },
'''
BIN = '''    PublishCrate {
        name: "wesley-bin",
        path: "crates/wesley-bin",
        dependencies: &["wesley-core", "wesley-emit-rust", "wesley-emit-typescript"],
    },
'''
if name == "order-core-before-ir":
    sub(rc, IR + CANON + CORE, CORE + IR + CANON)
elif name == "drop-bin-emit-rust-edge":
    sub(rc, '&["wesley-core", "wesley-emit-rust", "wesley-emit-typescript"]', '&["wesley-core", "wesley-emit-typescript"]')
elif name == "remove-cli-canon-entry":
    sub(rc, CANON, "")
elif name == "canon-missing-from-verified-args":
    sub(rc, '    "-p",\n    "wesley-cli-canon",\n', "")
elif name == "ir-missing-from-verified-args":
    sub(rc, '    "-p",\n    "wesley-ir",\n', "")
elif name == "canon-wrong-path":
    sub(rc, 'path: "crates/wesley-cli-canon"', 'path: "crates/wesley-ir"')
elif name == "remove-bin-entry":
    sub(rc, BIN, "")
elif name == "canon-moved-last":
    sub(rc, CANON, ""); t = rc.read_text(); rc.write_text(t.replace(BIN, BIN + CANON))
elif name == "ir-target-dep-on-canon":
    m = tree / "crates/wesley-ir/Cargo.toml"
    t = m.read_text()
    m.write_text(t.replace("[lints]", "[target.'cfg(unix)'.dependencies]\nwesley-cli-canon = { path = \"../wesley-cli-canon\", version = \"=0.4.0-alpha.2\" }\n\n[lints]", 1))
elif name == "ir-renamed-dep-on-canon":
    m = tree / "crates/wesley-ir/Cargo.toml"
    t = m.read_text()
    m.write_text(t.replace("[dependencies]\n", "[dependencies]\ncanon = { package = \"wesley-cli-canon\", path = \"../wesley-cli-canon\", version = \"=0.4.0-alpha.2\" }\n", 1))
else:
    sys.exit("unknown mutant " + name)
