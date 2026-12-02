import os
from pathlib import Path
import signal
import subprocess
import sys
import time

root = Path(__file__).resolve().parent.parent
pilot = root / 'pilot'
subject = root / 'subject'
log = root / 'evidence' / (sys.argv[1] + '.log')
command = [
    '/usr/bin/sandbox-exec', '-f', str(pilot / 'rules.sb'),
    '-D', f'SUBJECT={subject}', '-D', f'PILOT={pilot}', *sys.argv[2:],
]
environment = {
    'PATH': '/opt/homebrew/bin:/usr/bin:/bin', 'HOME': str(pilot),
    'CARGO_HOME': str(pilot / 'cargo'), 'TMPDIR': str(pilot / 'tmp'),
    'CARGO_TARGET_DIR': str(pilot / 'target'), 'CARGO_INCREMENTAL': '0',
    'CARGO_PROFILE_DEV_DEBUG': '0', 'CARGO_NET_OFFLINE': 'true',
    'CARGO_BUILD_JOBS': '2', 'GIT_CONFIG_NOSYSTEM': '1',
    'GIT_CONFIG_GLOBAL': '/dev/null', 'CARGO_TERM_COLOR': 'never',
}
reason = 'command completed'
with log.open('wb') as stream:
    process = subprocess.Popen(command, env=environment, cwd=subject, stdout=stream,
                               stderr=subprocess.STDOUT, start_new_session=True)
    try:
        start = time.monotonic()
        while process.poll() is None:
            size = 0
            for directory, _, files in os.walk(pilot, followlinks=False):
                for name in files:
                    try:
                        size += (Path(directory) / name).lstat().st_size
                    except FileNotFoundError:
                        continue
            if size > 1024**3 or log.stat().st_size > 8*1024**2 or time.monotonic()-start > 145:
                reason = 'pilot limit exceeded (1 GiB, 8 MiB log, or 145 seconds)'
                break
            time.sleep(.5)
    finally:
        if process.poll() is None:
            os.killpg(process.pid, signal.SIGKILL)
        status = process.wait()
log.with_suffix('.status').write_text(f'{status}\n{reason}\n')
print(status, reason)
print('\n'.join(log.read_text(errors='replace').splitlines()[-27:]))
sys.exit(status)
