"""Run the three coverage-guided parser targets against copies of the replay corpus."""

import json
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CORPUS = ROOT / "crates/wesley-core/tests/corpus/parser-cases.json"
TARGETS = ("schemas", "operations", "manifests")


def seed_target(corpus: object, target: str, directory: Path) -> None:
    """Write one target's nonempty seed set as UTF-8 without adding newlines."""
    if not isinstance(corpus, dict):
        raise ValueError("parser corpus must be a JSON object")
    cases: object = corpus.get(target)
    if not isinstance(cases, list) or not cases:
        raise ValueError(f"parser corpus has no {target} cases")
    for index, case in enumerate(cases):
        source: object = case.get("source") if isinstance(case, dict) else None
        if not isinstance(source, str):
            raise ValueError(f"{target} seed {index} must contain a source string")
        (directory / f"seed-{index}").write_bytes(source.encode("utf-8"))


def main() -> None:
    """Seed and run each fuzz target with a fixed budget and fail on a crash."""
    corpus: object = json.loads(CORPUS.read_text(encoding="utf-8"))
    for target in TARGETS:
        with tempfile.TemporaryDirectory(prefix=f"wesley-fuzz-{target}-") as scratch:
            seed_target(corpus, target, Path(scratch))
            subprocess.run(
                [
                    "cargo",
                    "+nightly-2026-12-03",
                    "fuzz",
                    "run",
                    "--dev",
                    target,
                    scratch,
                    "--",
                    "-runs=512",
                    "-seed=1",
                    "-max_len=4096",
                    "-timeout=5",
                ],
                cwd=ROOT,
                check=True,
                timeout=300,
            )


if __name__ == "__main__":
    main()
