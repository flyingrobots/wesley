"""Compare CLI exit, stdout and stderr between two built Wesley executables."""
import subprocess,sys,tempfile
from pathlib import Path
executables=[str(Path(value).resolve()) for value in sys.argv[1:]]
assert len(executables)==2
cases={
'repeated-field':('{ id id }','type Query { id: ID }'),
'inline-fragment':('{ child { ... on Child { id } } }','type Query { child: Child } type Child { id: ID }'),
'named-fragment':('{ ...Q ...Q } fragment Q on Query { id }','type Query { id: ID }'),
'cyclic-spread':('{ ...Q } fragment Q on Query { ...Q }','type Query { id: ID }'),
'unknown-fragment':('{ ...Q }','type Query { id: ID }'),
'missing-output':('{ child { id } }','type Query { child: Missing }'),
'scalar-subselection':('{ id { other } }','type Query { id: ID }'),
}
with tempfile.TemporaryDirectory() as root:
    for case,(op,schema) in cases.items():
        (Path(root)/'input.graphql').write_text(schema)
        (Path(root)/'query.graphql').write_text(op)
        results=[]
        for exe in executables:
            proc=subprocess.run([exe,'operation','selections','--schema','input.graphql','--operation','query.graphql'],capture_output=True,cwd=root)
            results.append((proc.returncode,proc.stdout,proc.stderr))
        assert results[0]==results[1], (case,results)
        code,out,err=results[1]
        print(f'{case} | {code} | {(out or err).decode().strip()}')
