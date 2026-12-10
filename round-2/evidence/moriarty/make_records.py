import json, hashlib, pathlib
E = pathlib.Path(__file__).parent
RED = {
"cli-canon-removed-from-publish-set":"published_set_includes_the_standalone_cli_canon_crate fails",
"core-published-before-ir":"ordering test fails: wesley-core must be published after wesley-ir",
"core-before-ir-with-edge-dropped":"declared_dependencies_match_the_manifests fails for wesley-core and/or ordering test reports wesley-core must be published after wesley-ir",
"cli-canon-gains-undeclared-core-dependency":"declared_dependencies_match_the_manifests fails for wesley-cli-canon and ordering test reports wesley-cli-canon must be published after wesley-core",
"cli-canon-published-last":"NONE (control: valid topological order; all tests should pass)",
"cli-canon-gains-target-specific-core-dependency":"declared_dependencies_match_the_manifests or ordering test fails for wesley-cli-canon (target-specific sibling edge)",
"cli-canon-gains-renamed-core-dependency":"declared_dependencies_match_the_manifests or ordering test fails for wesley-cli-canon (renamed sibling edge via package =)",
"cli-canon-gains-core-build-dependency":"declared_dependencies_match_the_manifests or ordering test fails for wesley-cli-canon (build-dependency edge)",
"cli-canon-gains-optional-core-dependency":"declared_dependencies_match_the_manifests or ordering test fails for wesley-cli-canon (optional edge)",
"cli-canon-gains-workspace-inherited-core-dependency":"declared_dependencies_match_the_manifests or ordering test fails for wesley-cli-canon (workspace-inherited edge)",
"ir-gains-core-dev-dependency":"declared_dependencies_match_the_manifests or ordering test fails for wesley-ir (dev-dependency edge on a later crate)",
"cli-canon-removed-from-verified-package-args":"every_crate_without_dependencies_is_verified_before_any_upload fails: wesley-cli-canon is not in the pre-upload package verification",
"verified-package-args-misname-cli-canon":"every_crate_without_dependencies_is_verified_before_any_upload fails for wesley-cli-canon",
"verified-package-args-gain-no-verify":"a test fails because the pre-upload package command no longer verifies (--no-verify)",
}
for n, red in RED.items():
    p = E / "mutants" / f"{n}.patch"
    rec = {"name": n, "base_head": "eb3bc1bea1608368db1290c13c35f97c26ad247f",
           "patch": {"path": f"mutants/{n}.patch", "sha256": hashlib.sha256(p.read_bytes()).hexdigest()},
           "command": ["sh", "-c", "cargo clean -p xtask --offline && cargo test -p xtask --offline --bin xtask release"], "expected_red": red}
    (E / f"{n}.json").write_text(json.dumps(rec, indent=2) + "\n")
print(len(RED))
