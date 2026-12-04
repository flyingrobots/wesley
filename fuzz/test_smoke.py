"""Check the parser smoke runner's timeout against an owned subprocess tree."""

from contextlib import ExitStack
import os
from pathlib import Path
import select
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
        """A ready child holds the observation pipe open until it stops."""
        with tempfile.TemporaryDirectory(prefix="wesley-smoke-timeout-") as scratch:
            cargo = Path(scratch) / "cargo"
            child = "import os, signal; os.write(1, b'R'); signal.pause()"
            command = [sys.executable, "-c", child]
            cargo.write_text(
                f"#!{sys.executable}\nimport subprocess\n"
                f"subprocess.run({command!r}, check=True)\n",
                encoding="utf-8",
            )
            cargo.chmod(0o755)
            path = os.pathsep.join((scratch, os.environ["PATH"]))
            self.check_timeout_closes_child_pipe(scratch, path)

    def check_timeout_closes_child_pipe(self, scratch: str, path: str) -> None:
        """Start the timeout after the child signals readiness."""
        read_end, write_end = os.pipe()
        start_process = subprocess.Popen

        with ExitStack() as resources:
            resources.callback(os.close, read_end)
            writer = resources.enter_context(os.fdopen(write_end, "wb"))

            def start_ready_cargo(
                command: list[str], *, cwd: Path, start_new_session: bool
            ) -> subprocess.Popen[bytes]:
                with writer:
                    process = start_process(
                        command, cwd=cwd, start_new_session=start_new_session, stdout=writer
                    )
                resources.callback(stop_process_group, process)
                ready, _, _ = select.select([read_end], [], [], 4)
                self.assertEqual(ready, [read_end], "Cargo child did not report readiness")
                self.assertEqual(os.read(read_end, 1), b"R")
                return process

            with patch.dict(os.environ, {"PATH": path}):
                with patch("smoke.subprocess.Popen", side_effect=start_ready_cargo):
                    with self.assertRaises(subprocess.TimeoutExpired):
                        run_target("schemas", scratch, timeout_seconds=0.05)
            closed, _, _ = select.select([read_end], [], [], 0.5)
            self.assertEqual(closed, [read_end], "Cargo child kept its pipe open after timeout")
            self.assertEqual(os.read(read_end, 1), b"")


def stop_process_group(process: subprocess.Popen[bytes]) -> None:
    """Stop any remaining child even when an assertion fails."""
    try:
        os.killpg(process.pid, signal.SIGKILL)
    except ProcessLookupError:
        pass
    process.wait()
