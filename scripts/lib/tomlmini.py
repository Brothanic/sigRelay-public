"""A strict parser for the small TOML subset used by the gate manifests.

Python 3.9 has no tomllib, and the gates must run on the system python3
without installing anything. Supported: comments, [table], [[array.of.tables]],
bare or quoted keys, basic strings, integers, floats, booleans, bare dates
(YYYY-MM-DD, returned as str) and arrays of those values (may span lines).
Anything else raises TomlError, so a manifest cannot be silently misread.
"""

import re

_KEY = re.compile(r"[A-Za-z0-9_-]+$")
_DATE = re.compile(r"\d{4}-\d{2}-\d{2}$")
_INT = re.compile(r"[+-]?\d+$")
_FLOAT = re.compile(r"[+-]?\d+\.\d+$")
_ESC = {"n": "\n", "t": "\t", '"': '"', "\\": "\\"}


class TomlError(ValueError):
    pass


def _strip_comment(line):
    out, in_str, esc = [], False, False
    for ch in line:
        if in_str:
            if esc:
                esc = False
            elif ch == "\\":
                esc = True
            elif ch == '"':
                in_str = False
        elif ch == '"':
            in_str = True
        elif ch == "#":
            break
        out.append(ch)
    return "".join(out).strip()


def _parse_string(text, pos):
    out, i = [], pos + 1
    while i < len(text):
        ch = text[i]
        if ch == '"':
            return "".join(out), i + 1
        if ch == "\\":
            nxt = text[i + 1:i + 2]
            if nxt not in _ESC:
                raise TomlError("unsupported escape \\%s" % nxt)
            out.append(_ESC[nxt])
            i += 2
            continue
        out.append(ch)
        i += 1
    raise TomlError("unterminated string")


def _parse_value(text, pos):
    while pos < len(text) and text[pos] in " \t":
        pos += 1
    if pos >= len(text):
        raise TomlError("missing value")
    if text[pos] == '"':
        return _parse_string(text, pos)
    if text[pos] == "[":
        items, pos = [], pos + 1
        while True:
            while pos < len(text) and text[pos] in " \t\n,":
                pos += 1
            if pos < len(text) and text[pos] == "]":
                return items, pos + 1
            if pos >= len(text):
                raise TomlError("unterminated array")
            value, pos = _parse_value(text, pos)
            items.append(value)
    end = pos
    while end < len(text) and text[end] not in ",]\n \t":
        end += 1
    word = text[pos:end]
    if word in ("true", "false"):
        return word == "true", end
    if _INT.match(word):
        return int(word), end
    if _FLOAT.match(word):
        return float(word), end
    if _DATE.match(word):
        return word, end
    raise TomlError("unsupported value %r" % word)


def _key(raw):
    raw = raw.strip()
    if raw.startswith('"') and raw.endswith('"') and len(raw) >= 2:
        return raw[1:-1]
    if not _KEY.match(raw):
        raise TomlError("bad key %r" % raw)
    return raw


def _logical_lines(text):
    """Join lines of a multi-line array into one logical line."""
    buf, depth = [], 0
    for lineno, raw in enumerate(text.splitlines(), 1):
        line = _strip_comment(raw)
        if not line and not buf:
            continue
        buf.append(line)
        in_str = False
        for ch in line:
            if ch == '"':
                in_str = not in_str
            elif not in_str and ch == "[" and "=" in "".join(buf):
                depth += 1
            elif not in_str and ch == "]" and depth:
                depth -= 1
        if depth == 0:
            yield lineno, "\n".join(buf)
            buf = []
    if buf:
        raise TomlError("unterminated array at end of file")


def loads(text):
    root = {}
    current = root
    for lineno, line in _logical_lines(text):
        try:
            if line.startswith("[["):
                if not line.endswith("]]"):
                    raise TomlError("bad array-of-tables header")
                current = {}
                _container(root, line[2:-2], array=True).append(current)
            elif line.startswith("["):
                if not line.endswith("]"):
                    raise TomlError("bad table header")
                current = _container(root, line[1:-1], array=False)
            else:
                key, sep, rest = line.partition("=")
                if not sep:
                    raise TomlError("expected key = value")
                name = _key(key)
                if name in current:
                    raise TomlError("duplicate key %r" % name)
                value, end = _parse_value(rest, 0)
                if rest[end:].strip():
                    raise TomlError("trailing text after value")
                current[name] = value
        except TomlError as err:
            raise TomlError("line %d: %s" % (lineno, err))
    return root


def _container(root, dotted, array):
    parts = [_key(p) for p in dotted.split(".")]
    node = root
    for part in parts[:-1]:
        node = node.setdefault(part, {})
        if isinstance(node, list):
            node = node[-1]
    last = parts[-1]
    if array:
        node = node.setdefault(last, [])
        if not isinstance(node, list):
            raise TomlError("%s is not an array of tables" % dotted)
        return node
    if last in node:
        raise TomlError("duplicate table %s" % dotted)
    node[last] = {}
    return node[last]


def load(path):
    with open(path, encoding="utf-8") as handle:
        return loads(handle.read())
