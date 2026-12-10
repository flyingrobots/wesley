import json, sys, os, copy
out = sys.argv[1]
base = {
  "apiVersion": "wesley.target-descriptor/v1",
  "name": "hello-wesley-target",
  "protocol": {"kind": "external-process", "version": "wesley.target-process/v1"},
  "command": {"program": "./bin/hello-wesley-target"},
  "execution": {"timeoutMs": 30000},
  "capabilities": {"inputs": ["wesley.l1-ir/v1"], "outputs": ["wesley.target-artifact-manifest/v1"]},
  "outputs": {"defaultOutDir": "generated/hello"}
}
def cap(**kw):
    d = copy.deepcopy(base)
    for k, v in kw.items():
        d["capabilities"][k] = v
    return d
cases = {
  "01-omit-both": cap(),
  "02-omit-network": cap(requiresAmbientFilesystem=False),
  "03-omit-ambient": cap(requiresNetwork=False),
  "04-both-false": cap(requiresNetwork=False, requiresAmbientFilesystem=False),
  "05-network-true": cap(requiresNetwork=True),
  "06-ambient-true": cap(requiresAmbientFilesystem=True),
  "07-network-null": cap(requiresNetwork=None),
  "08-network-zero": cap(requiresNetwork=0),
  "09-network-string-false": cap(requiresNetwork="false"),
  "10-network-false-ambient-true": cap(requiresNetwork=False, requiresAmbientFilesystem=True),
  "11-ambient-null": cap(requiresAmbientFilesystem=None),
  "12-network-empty-object": cap(requiresNetwork={}),
  "13-network-array-false": cap(requiresNetwork=[False]),
}
d = copy.deepcopy(base); del d["capabilities"]["inputs"]; cases["14-omit-inputs"] = d
d = copy.deepcopy(base); d["capabilities"] = {}; cases["15-empty-capabilities"] = d
d = copy.deepcopy(base); d["execution"]["timeoutMs"] = 30000.0; cases["16-timeout-float"] = d
for name, value in cases.items():
    with open(os.path.join(out, name + ".json"), "w") as f:
        json.dump(value, f, indent=2)
# raw-text cases
raw = json.dumps(base, indent=2)
dup = raw.replace('"outputs": [\n      "wesley.target-artifact-manifest/v1"\n    ]',
  '"outputs": [\n      "wesley.target-artifact-manifest/v1"\n    ],\n    "requiresNetwork": true,\n    "requiresNetwork": false')
assert dup != raw
open(os.path.join(out, "17-duplicate-network-true-then-false.json"), "w").write(dup)
dup2 = raw.replace('"outputs": [\n      "wesley.target-artifact-manifest/v1"\n    ]',
  '"outputs": [\n      "wesley.target-artifact-manifest/v1"\n    ],\n    "requiresNetwork": false,\n    "requiresNetwork": true')
open(os.path.join(out, "18-duplicate-network-false-then-true.json"), "w").write(dup2)
