"""Independent CPython reader for a reviewed Wesley TOML v1 test bundle."""

from __future__ import annotations

import datetime as dt
import hashlib
import json
import re
import sys
import tomllib
import unicodedata
from pathlib import Path


def read_bytes(path: str, limit: int) -> bytes:
    with Path(path).open("rb") as stream:
        data = stream.read(limit + 1)
    if len(data) > limit:
        raise ValueError(f"fixture exceeds {limit} bytes")
    return data


def mapping(value: object) -> dict[str, object]:
    if not isinstance(value, dict):
        raise TypeError("expected schema object")
    return value


def unique(pairs: list[tuple[str, object]]) -> dict[str, object]:
    result = dict(pairs)
    if len(result) != len(pairs):
        raise ValueError("duplicate schema key")
    return result


# tomllib has already parsed the entire document. Its public values lose the
# distinction between a header and [{...}]. Harvest real headers, consuming
# strings and comments as single tokens so their contents cannot fake one.
_TOKENS = re.compile(
    r"(?m)^[ \t]*(?P<header>(?=\[\[))|(?P<bracket>[\[\]])|#[^\n]*"
    r'|"""(?:[^"\\]|\\[\s\S]|"(?!""))*"{3,5}'
    r"|'''(?:[^']|'(?!''))*'{3,5}"
    r'|"(?:[^"\\]|\\.)*"'
    r"|'[^']*'"
)


# tomllib has no parse_int hook. Only after its decimal conversion limit
# interrupts a parse, locate long integer values for one bounded retry.
# Consume quoted strings and comments intact. Only '=' and array delimiters
# introduce values, so even numeric bare keys and table names stay untouched.
_VALUE_TOKENS = re.compile(
    _TOKENS.pattern + r"|(?P<number>[+-]?[1-9](?:_?[0-9]){10,})|\S"
)
_FLOAT_SUFFIX = re.compile(r"\.[0-9]|[Ee][+-]?[0-9]")


def bounded_integers(text: str, limit: int) -> str:
    parts: list[str] = []
    start = 0
    containers: list[str] = []
    value = False
    for token in _VALUE_TOKENS.finditer(text):
        raw = token.group()
        if token.lastgroup == "header" or raw.startswith("#"):
            continue
        if value and token.lastgroup == "number":
            end = token.end()
            if len(
                raw.lstrip("+-").replace("_", "")
            ) > limit and not _FLOAT_SUFFIX.match(text, end):
                # Keep sign, type and character offsets. Both values exceed
                # the signed 32-bit domain, so neither can be returned.
                sign = raw[:1] if raw.startswith(("+", "-")) else ""
                parts.extend(
                    [text[start : token.start()], (sign + "9999999999").rjust(len(raw))]
                )
                start = end
        if value and raw in ("[", "{"):
            containers.append(raw)
            value = raw == "["
        else:
            if containers and raw in ("]", "}"):
                containers.pop()
            value = raw == "=" or (raw == "," and containers[-1:] == ["["])
    parts.append(text[start:])
    return "".join(parts)


def table_arrays(text: str, root: dict[str, object]) -> dict[int, int]:
    counts: dict[int, int] = {}
    depth = 0
    for token in _TOKENS.finditer(text):
        if token.lastgroup == "bracket":
            depth += 1 if token.group() == "[" else -1
        if token.lastgroup != "header" or depth:
            continue
        # Inside an array even a complete line [[1]] is a value. At the
        # document level ask tomllib itself to decode the header's key path.
        end = text.find("\n", token.start())
        line = text[token.start() : None if end == -1 else end]
        header: object = tomllib.loads(line.removesuffix("\r"))
        current: object = root
        while isinstance(header, dict):
            if isinstance(current, list):
                current = current[counts[id(current)] - 1]
            key, header = next(iter(header.items()))
            current = mapping(current)[key]
        counts[id(current)] = counts.get(id(current), 0) + 1
    return counts


def pointer(parent: str, key: str) -> str:
    return parent + "/" + key.replace("~", "~0").replace("/", "~1")


def kind(value: object) -> str:
    return {
        str: "string",
        list: "array",
        int: "integer",
        bool: "boolean",
        dict: "table",
        float: "float",
        dt.datetime: "datetime",
        dt.date: "datetime",
        dt.time: "datetime",
    }[type(value)]


def refusal(path: str, observed: str, reason: str) -> dict[str, object]:
    phase = "semantic" if reason in {"path", "date", "digest"} else "structural"
    return {"phase": phase, "path": path, "kind": observed, "reason": reason}


def scalar(rule: dict[str, object], value: str) -> str | None:
    if "enum" in rule:
        options = rule["enum"]
        if not isinstance(options, list):
            raise ValueError("invalid enum")
        return None if value in options else "enum"
    if rule == {"type": "string"}:
        return None
    if rule == {
        "type": "string",
        "minLength": 10,
        "maxLength": 10,
        "pattern": "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])$",
    }:
        try:
            if dt.date.fromisoformat(value).isoformat() == value:
                return None
        except ValueError:
            return "date"
        return "date"
    if rule == {
        "type": "string",
        "minLength": 64,
        "maxLength": 64,
        "pattern": "^[0-9a-f]{64}$",
    }:
        return None if re.fullmatch("[0-9a-f]{64}", value) else "digest"
    if rule == {
        "type": "string",
        "minLength": 1,
        "pattern": "^[^/]+(/[^/]+)*$",
        "not": {"pattern": r"[:\\\u0000-\u001f\u007f-\u009f]|(^|/)\.{1,2}(/|$)"},
    }:
        if any(ch in "\\:" or unicodedata.category(ch) == "Cc" for ch in value):
            return "path"
        return "path" if set(value.split("/")) & {"", ".", ".."} else None
    raise ValueError("unrecognized string constraints")


class Profile:
    """Validate decoded native objects before the first JSON projection."""

    def __init__(self, schema: dict[str, object], headers: dict[int, int]) -> None:
        self.definitions = mapping(schema["$defs"])
        self.headers = headers

    def check(
        self, value: object, rule: dict[str, object], path: str
    ) -> dict[str, object] | None:
        if "$ref" in rule:
            ref = rule["$ref"]
            if not isinstance(ref, str) or not ref.startswith("#/$defs/"):
                raise ValueError("invalid local reference")
            rule = mapping(self.definitions[ref.removeprefix("#/$defs/")])
        expected = rule["type"]
        actual = kind(value)
        if actual != ("table" if expected == "object" else expected):
            return refusal(path, actual, "type")
        if isinstance(value, dict):
            return self.table(value, rule, path)
        if isinstance(value, list):
            return self.array(value, mapping(rule["items"]), path)
        if type(value) is int and not -(2**31) <= value < 2**31:
            return refusal(path, actual, "range")
        if isinstance(value, str) and (reason := scalar(rule, value)):
            return refusal(path, actual, reason)
        return None

    def table(
        self, obj: dict[str, object], rule: dict[str, object], path: str
    ) -> dict[str, object] | None:
        fields = mapping(rule["properties"])
        keys = rule["required"]
        if not isinstance(keys, list) or rule["additionalProperties"] is not False:
            raise ValueError("expected a closed table")
        for name in sorted(obj):
            child = pointer(path, name)
            if name not in fields:
                return refusal(child, kind(obj[name]), "unknown")
            if error := self.check(obj[name], mapping(fields[name]), child):
                return error
        for name in keys:
            if name not in obj:
                return refusal(pointer(path, name), "missing", "required")
        return None

    def array(
        self, values: list[object], rule: dict[str, object], path: str
    ) -> dict[str, object] | None:
        for index, element in enumerate(values):
            child = pointer(path, str(index))
            if isinstance(element, dict) and id(values) not in self.headers:
                return refusal(child, "table", "array-table")
            if error := self.check(element, rule, child):
                return error
        return None


def syntax_span(text: str, error: tomllib.TOMLDecodeError) -> list[int] | None:
    # Python 3.11–3.13 publish the location only in the parser diagnostic.
    # Use original CRLF bytes when converting the one-based character column.
    if str(error).endswith("(at end of document)"):
        return [len(text.encode())] * 2
    location = re.search(r"\(at line (\d+), column (\d+)\)$", str(error))
    if not location:
        return None
    line, column = map(int, location.groups())
    lines = text.split("\n")
    prefix = "\n".join([*lines[: line - 1], lines[line - 1][: column - 1]])
    return [len(prefix.encode())] * 2


def decode(
    raw: bytes, schema: dict[str, object]
) -> tuple[dict[str, object], list[int] | None, bool]:
    retried = False
    try:
        text = raw.decode("utf-8")
        try:
            document = tomllib.loads(text)
        except tomllib.TOMLDecodeError:
            raise
        except ValueError as error:
            limit = sys.get_int_max_str_digits()
            if not limit or not str(error).startswith(
                f"Exceeds the limit ({limit} digits) for integer string conversion:"
            ):
                raise
            bounded = bounded_integers(text, limit)
            if bounded == text:
                raise
            retried = True
            document = tomllib.loads(bounded)
    except UnicodeDecodeError as error:
        return {"phase": "syntax"}, [error.start, error.end], False
    except tomllib.TOMLDecodeError as error:
        return {"phase": "syntax"}, syntax_span(text, error), retried
    profile = Profile(schema, table_arrays(text, document))
    error = profile.check(document, schema, "")
    if retried and not error:
        raise ValueError("an out-of-domain integer cannot yield an accepted tree")
    return error or {"phase": "accepted", "value": document}, None, retried


def main(args: list[str]) -> int:
    if not ((3, 11) <= sys.version_info < (3, 15)):
        print("expected Python 3.11–3.14 for TOML 1.0", file=sys.stderr)
        return 2
    if len(args) != 2:
        print("expected decode.py SCHEMA FILE", file=sys.stderr)
        return 2
    try:
        schema_bytes = read_bytes(args[0], 4_194_304)
        schema = mapping(
            json.loads(schema_bytes.decode("utf-8"), object_pairs_hook=unique)
        )
        if (
            schema.get("$schema") != "https://json-schema.org/draft/2020-12/schema"
            or schema.get("type") != "object"
        ):
            raise ValueError("expected a Wesley v1 schema")
        raw = read_bytes(args[1], 262_144)
        result, span, retried = decode(raw, schema)
    except (TypeError, ValueError, OSError, KeyError, RecursionError) as error:
        print(f"cannot evaluate fixture ({type(error).__name__})", file=sys.stderr)
        return 2
    print(
        json.dumps(
            {
                "_schema": {"id": "wesley.toml_decode", "version": "1.0.0"},
                "decoder": "tomllib",
                **({"integerLimitRetry": True} if retried else {}),
                "parserPhase": "syntax" if result["phase"] == "syntax" else "parsed",
                "result": result,
                "span": span,
                "inputSha256": hashlib.sha256(raw).hexdigest(),
                "schemaSha256": hashlib.sha256(schema_bytes).hexdigest(),
            },
            sort_keys=True,
            allow_nan=False,
        )
    )
    return 0 if result["phase"] == "accepted" else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
