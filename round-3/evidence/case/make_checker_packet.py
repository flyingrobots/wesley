"""Front office, case wesley-pr1130-r6: write front/checker-header.json (the case header plus the
checker's phase and reviewer basis) inside the case directory. Writes nothing else; deletes nothing."""
import json
from pathlib import Path

case = Path("~/.local/state/baker-street/cases/wesley-pr1130-r6")
header = json.loads((case / "front/header.json").read_text())
header["phase"] = "Decision check (standard tier)"
header["write_directory"] = str(case / "checker")
header["reviewer_basis"] = "FRESH_AGENT"
header["reviewer_basis_note"] = (
    "A new context that has not seen the investigators' work in progress, the front office's "
    "reasoning beyond the draft case, or earlier rounds' checks. It reads the draft case, the frozen "
    "testimony and the underlying evidence."
)
(case / "front/checker-header.json").write_text(json.dumps(header, indent=2) + "\n")
print("wrote", case / "front/checker-header.json")
