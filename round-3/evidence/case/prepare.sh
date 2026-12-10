#!/bin/bash
# Front office, case wesley-pr1130-r6: apply repository preferences to the header, then build the
# initial-inquiry packets (holmes, watson, moriarty; stateful review is not applicable: the gate has
# no polling, saved evidence, readiness decision or recovery command). Writes only inside the case
# directory. Deletes nothing.
set -euo pipefail
CASE=~/.local/state/baker-street/cases/wesley-pr1130-r6
SKILL=~/.claude/skills/baker-street
cd "$SKILL" || exit 1
mkdir -p "$CASE/holmes" "$CASE/watson" "$CASE/moriarty" "$CASE/checker" "$CASE/blind_pass"
python3.12 -m scripts.prepare_header --repository "$CASE/tree-holmes" --header "$CASE/front/header-input.json" --plain --tier standard > "$CASE/front/header.json"
python3.12 scripts/build_packet.py --role holmes --header "$CASE/front/header.json" --out "$CASE/packets/holmes.md"
python3.12 scripts/build_packet.py --role watson --header "$CASE/front/header.json" --out "$CASE/packets/watson.md"
python3.12 scripts/build_packet.py --role moriarty --header "$CASE/front/header.json" --out "$CASE/packets/moriarty.md"
shasum -a 256 "$CASE/front/header-input.json" "$CASE/front/header.json" "$CASE/packets/holmes.md" "$CASE/packets/watson.md" "$CASE/packets/moriarty.md"
