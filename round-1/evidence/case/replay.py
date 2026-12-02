"""Replay operation-selection origin and output controls with a supplied Wesley binary."""
from pathlib import Path
from subprocess import run
from tempfile import TemporaryDirectory
import sys

binary = str(Path(sys.argv[1]).resolve())
cases = [
    ("unknown return", "type Query { viewer: Missing }", "{ viewer { id } }", "schema.graphql:", 1),
    ("list return", "type Query { viewer: [Missing!]! }", "{ viewer { id } }", "schema.graphql:", 1),
    ("unknown field", "type Query { id: ID }", "{ alien }", "query.graphql:", 1),
    ("unknown fragment", "type Query { id: ID }", "{ ...Missing }", "query.graphql:", 1),
    ("scalar subselection", "type Query { id: ID }", "{ id { alien } }", "query.graphql:", 1),
    ("valid selection", "type Query { id: ID }", "{ id }", "Query.id", 0),
]
with TemporaryDirectory() as directory:
    root = Path(directory)
    for title, schema, operation, expected, code in cases:
        (root / "schema.graphql").write_text(schema)
        (root / "query.graphql").write_text(operation)
        result = run([binary, "operation", "selections", "--schema", "schema.graphql", "--operation", "query.graphql"], cwd=root, text=True, capture_output=True)
        observed = (result.stderr if code else result.stdout).strip()
        print(f"{title} | exit {result.returncode} | {observed}")
        assert result.returncode == code and (observed.startswith(expected) if code else expected in observed)
