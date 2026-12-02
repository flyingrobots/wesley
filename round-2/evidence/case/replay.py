"""Replay diagnostic attribution with two independently built Wesley binaries."""

from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory


def run(command, cwd):
    return subprocess.run(command, cwd=cwd, text=True, capture_output=True, check=False)


def git(cwd, *args):
    result = run(['git', *args], cwd)
    result.check_returncode()
    return result.stdout


def diagnostic(label, binary, cwd, args, root):
    result = run([binary, *args], cwd)
    stderr = result.stderr.replace(str(root), '<fixture>').strip()
    print(f'{label}: exit {result.returncode} · {stderr}')
    assert result.returncode == 1
    return result.stderr.strip()


with TemporaryDirectory() as scratch:
    root = Path(scratch).resolve()
    nested = root / 'schemas' / 'nested'
    nested.mkdir(parents=True)
    schema = nested / 'probe.graphql'
    git(root, 'init', '-q', '--template=')
    broken = 'type Query {\n  ok String\n}\n'
    schema.write_text(broken)
    git(root, 'add', '.')
    git(root, '-c', 'commit.gpgsign=false', '-c', 'user.name=Fixture', '-c',
        'user.email=fixture@example.com', 'commit', '-qm', 'Record the malformed input')
    schema.write_text('type Query { ok: String }\n')
    (nested / 'bad-root.graphql').write_text('schema { query: Missing }\n')
    (nested / 'good-operation.graphql').write_text('query { ok }\n')
    (nested / 'bad-operation.graphql').write_text('query {\n')
    for edition, binary in zip(('prior', 'renewed'), sys.argv[1:]):
        for label, cwd, path in (
            ('root', root, 'schemas/nested/probe.graphql'),
            ('nested', nested, 'probe.graphql'),
            ('absolute', nested, str(schema)),
        ):
            stderr = diagnostic(f'{edition} {label}', binary, cwd,
                                ['schema', 'diff', '--schema', path, '--against', 'HEAD'], root)
            locator, sep, _ = stderr.partition(':2:6:')
            assert sep
            show = run(['git', 'show', locator], cwd)
            print(f'{edition} {label} Git lookup: exit {show.returncode}')
            if edition == 'renewed':
                assert locator == 'HEAD:schemas/nested/probe.graphql'
                assert show.returncode == 0 and show.stdout == broken
            elif label != 'root':
                assert locator != 'HEAD:schemas/nested/probe.graphql'
        root_error = diagnostic(f'{edition} missing root', binary, nested,
                                ['operation', 'selections', '--schema', 'bad-root.graphql',
                                 '--operation', 'good-operation.graphql'], root)
        assert root_error.startswith('bad-root.graphql:' if edition == 'renewed'
                                     else 'good-operation.graphql:')
        syntax_error = diagnostic(f'{edition} malformed operation', binary, nested,
                                  ['operation', 'selections', '--schema', 'probe.graphql',
                                   '--operation', 'bad-operation.graphql'], root)
        assert syntax_error.startswith('bad-operation.graphql:')
        good = run([binary, 'operation', 'selections', '--schema', 'probe.graphql',
                    '--operation', 'good-operation.graphql'], nested)
        assert good.returncode == 0 and 'Query.ok' in good.stdout
        print(f'{edition} valid selections: exit 0 · Query.ok')
