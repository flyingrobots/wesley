import json, sys
path, kind = sys.argv[1], sys.argv[2]
s = json.load(open(path))
cap = s["properties"]["capabilities"]
if kind == "req-network":
    cap["required"].append("requiresNetwork")
elif kind == "noconst-ambient":
    del cap["properties"]["requiresAmbientFilesystem"]["const"]
else:
    raise SystemExit("unknown kind")
json.dump(s, open(path, "w"), indent=2)
