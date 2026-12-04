"""Check the parser smoke runner's timeout against an owned subprocess tree."""

import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

from smoke import run_target


class SmokeTimeoutTest(unittest.TestCase):
    """A timeout must stop Cargo's descendants before returning."""

    def test_timeout_stops_cargo_descendant(self) -> None:
        """Use the operating system's process state as the cleanup oracle."""
        with tempfile.TemporaryDirectory(prefix="wesley-smoke-timeout-") as scratch:
            directory = Path(scratch)
            marker = directory / "child.pid"
            cargo = directory / "cargo"
            child_source = (
                "import os, signal, sys; from pathlib import Path; "
                "Path(sys.argv[1]).write_text(str(os.getpid())); signal.pause()"
            )
            command = [sys.executable, "-c", child_source, str(marker)]
            cargo.write_text(
                f"#!{sys.executable}\nimport subprocess\n"
                f"subprocess.run({command!r}, check=True)\n",
                encoding="utf-8",
            )
            cargo.chmod(0o755)
            path = os.pathsep.join((scratch, os.environ["PATH"]))
            with patch.dict(os.environ, {"PATH": path}):
                with self.assertRaises(subprocess.TimeoutExpired):
                    run_target("schemas", scratch, timeout_seconds=1)
            child_pid = int(marker.read_text(encoding="utf-8"))
            state = subprocess.run(
                ["ps", "-o", "state=", "-p", str(child_pid)],
                capture_output=True,
                check=False,
                text=True,
            ).stdout.strip()
            if state and not state.startswith("Z"):
                os.kill(child_pid, signal.SIGKILL)
                self.fail(f"Cargo child {child_pid} still running after timeout: {state}")
