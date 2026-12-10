"""Apply one named schema mutation to a tree's target descriptor schema. Exact-text edits; refuse on ambiguity."""
import subprocess, sys
name, tree = sys.argv[1], sys.argv[2]
path = f"{tree}/schemas/wesley-target-descriptor-v1.schema.json"
text = open(path).read()
REQ = '"required": ["inputs", "outputs"],'
NET = '"requiresNetwork": {\n          "type": "boolean",\n          "const": false,\n          "default": false\n        }'
AMB = '"requiresAmbientFilesystem": {\n          "type": "boolean",\n          "const": false,\n          "default": false\n        }'
def sub(old, new):
    global text
    assert text.count(old) == 1, (old, text.count(old))
    text = text.replace(old, new)
if name == "head":
    pass
elif name == "mainschema":
    text = subprocess.run(["git", "-C", "~/git/wesley", "show",
        "4a9b8a91c79142d504bec45305dccf5e326c4072:schemas/wesley-target-descriptor-v1.schema.json"],
        check=True, capture_output=True, text=True).stdout
elif name == "req-network":
    sub(REQ, '"required": ["inputs", "outputs", "requiresNetwork"],')
elif name == "req-ambient":
    sub(REQ, '"required": ["inputs", "outputs", "requiresAmbientFilesystem"],')
elif name == "noconst-network":
    sub(NET, NET.replace('\n          "const": false,', ''))
elif name == "noconst-ambient":
    sub(AMB, AMB.replace('\n          "const": false,', ''))
elif name == "default-true-network":
    sub(NET, NET.replace('"default": false', '"default": true'))
elif name == "nodefault":
    sub(NET, NET.replace(',\n          "default": false', ''))
    sub(AMB, AMB.replace(',\n          "default": false', ''))
else:
    sys.exit(f"unknown mutation {name}")
open(path, "w").write(text)
