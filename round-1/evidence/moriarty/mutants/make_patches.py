import pathlib, subprocess, sys
tree = pathlib.Path(sys.argv[1]); out = pathlib.Path(sys.argv[2])
rc = tree/"xtask/src/release_crates.rs"; canon_toml = tree/"crates/wesley-cli-canon/Cargo.toml"
orig = rc.read_text(); orig_toml = canon_toml.read_text()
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
assert orig.count(IR)==1 and orig.count(CANON)==1 and orig.count(CORE)==1
END = "];\n\n#[cfg(test)]"
mut = {
 "cli-canon-removed-from-publish-set": (orig.replace(CANON,""), None),
 "core-published-before-ir": (orig.replace(IR+CANON+CORE, CANON+CORE+IR), None),
 "core-before-ir-with-edge-dropped": (orig.replace(IR+CANON+CORE, CANON+CORE.replace('&["wesley-ir"]','&[]')+IR), None),
 "cli-canon-published-last": (orig.replace(CANON,"").replace(END, CANON+END), None),
 "cli-canon-gains-undeclared-core-dependency": (None, orig_toml.replace("[dependencies]\n", '[dependencies]\nwesley-core = { path = "../wesley-core", version = "=0.4.0-alpha.2", default-features = false }\n')),
}
for name,(src,toml) in mut.items():
    if src is not None: rc.write_text(src)
    if toml is not None: canon_toml.write_text(toml)
    d = subprocess.run(["git","diff","--binary"],cwd=tree,capture_output=True,check=True).stdout
    assert d, name
    (out/f"{name}.patch").write_bytes(d)
    rc.write_text(orig); canon_toml.write_text(orig_toml)
assert subprocess.run(["git","diff","--quiet"],cwd=tree).returncode==0
