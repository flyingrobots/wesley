import sys, json, re
for line in open(sys.argv[1]):
    parts = line.rstrip("\n").split("\t")
    name = parts[0]; jexit = parts[1]; stdout = parts[2][len("stdout="):]; hexit = parts[4]; human = parts[5][len("human="):]
    dec = json.JSONDecoder(); i = 0; objs = []
    while i < len(stdout):
        while i < len(stdout) and stdout[i].isspace(): i += 1
        if i >= len(stdout): break
        o, j = dec.raw_decode(stdout, i); objs.append(o); i = j
    summary = []
    for o in objs:
        v = o.get("value")
        if isinstance(v, dict) and "valid" in v:
            summary.append("valid=%s codes=%s" % (v["valid"], [d["code"] for d in v["diagnostics"]]))
        elif o.get("event") in ("error",) or "error" in o or "message" in o:
            summary.append(json.dumps({k: o[k] for k in o if k in ("event","code","message","error")})[:300])
    human = re.sub(r"/private/\S+", "<path>", human)
    print(f"{name}\t{jexit}\t{'; '.join(summary)}\t{hexit}\t{human[:220]}")
