"""Lexer-aware Rust scanner: function spans, inline test modules, cfg(test) use.

It is not a full parser. It blanks comments and literals, then walks braces.
Known gaps (documented in docs/gates.md): macro-generated items are invisible,
and a function's span starts at its `fn` line, not at its attributes.
"""

import re

_TOKEN = re.compile(r"[A-Za-z_][A-Za-z0-9_]*!?|::|->|=>|[{}()\[\];#!,<>=:&]")
_ITEM_PREV = {None, ";", "{", "}", "]", "unsafe", "default", "pub", ")"}
_SKIP_MODIFIERS = {"pub", "unsafe", "async", "const", "extern", "default", "crate", "in", "super", "self"}


def strip(text):
    """Blank comments and string/char literal contents; keep newlines and length."""
    out = list(text)
    n, i = len(text), 0

    def blank(a, b):
        for k in range(a, b):
            if out[k] != "\n":
                out[k] = " "

    while i < n:
        ch = text[i]
        nxt = text[i + 1] if i + 1 < n else ""
        if ch == "/" and nxt == "/":
            j = text.find("\n", i)
            j = n if j < 0 else j
            blank(i, j)
            i = j
        elif ch == "/" and nxt == "*":
            depth, j = 1, i + 2
            while j < n and depth:
                if text.startswith("/*", j):
                    depth, j = depth + 1, j + 2
                elif text.startswith("*/", j):
                    depth, j = depth - 1, j + 2
                else:
                    j += 1
            blank(i, j)
            i = j
        elif ch in "rbc" and (i == 0 or not (text[i - 1].isalnum() or text[i - 1] == "_")):
            m = re.match(r'(?:br|cr|r)(#*)"', text[i:i + 300])
            if m:
                close = '"' + m.group(1)
                j = text.find(close, i + m.end())
                j = n if j < 0 else j + len(close)
                blank(i + 1, j - 1)
                i = j
            else:
                i += 1
        elif ch == '"':
            j = i + 1
            while j < n and text[j] != '"':
                j += 2 if text[j] == "\\" else 1
            blank(i + 1, j)
            i = j + 1
        elif ch == "'":
            if nxt == "\\":
                j = text.find("'", i + 2)
                j = n if j < 0 else j
                blank(i + 1, j)
                i = j + 1
            elif i + 2 < n and text[i + 2] == "'":
                blank(i + 1, i + 2)
                i += 3
            else:
                i += 1  # lifetime or label
        else:
            i += 1
    return "".join(out)


def _attr_is_test_cfg(attr):
    """attr is the text inside #[...]; True when it is a cfg/cfg_attr naming `test`."""
    m = re.match(r"\s*(cfg|cfg_attr)\s*\((.*)\)\s*$", attr, re.S)
    if not m:
        return False
    pred = m.group(2)
    if m.group(1) == "cfg_attr":
        depth = 0
        for k, ch in enumerate(pred):
            if ch == "(":
                depth += 1
            elif ch == ")":
                depth -= 1
            elif ch == "," and depth == 0:
                pred = pred[:k]
                break
    return re.search(r"\btest\b", pred) is not None


def _is_test_module_cfg(attr):
    return _attr_is_test_cfg(attr) and "not" not in attr and attr.strip().startswith("cfg(")


class Scan(object):
    def __init__(self):
        self.functions = []  # dicts: name, qualname, start, end, lines, test
        self.test_modules = []  # dicts: name, start, end, lines
        self.cfg_violations = []  # dicts: line, kind


class _Walker(object):
    """One pass over the tokens of a blanked source file."""

    def __init__(self, code, test_file):
        self.code = code
        self.line_starts = [0] + [m.end() for m in re.finditer("\n", code)]
        self.tokens = [(m.group(0), m.start()) for m in _TOKEN.finditer(code)]
        self.result = Scan()
        self.stack = []  # (kind, label, test, start_line, name)
        self.pending_attrs = []  # (attr text, line)
        self.pending_item = None
        self.file_test = test_file

    def line_of(self, pos):
        lo, hi = 0, len(self.line_starts) - 1
        while lo < hi:
            mid = (lo + hi + 1) // 2
            if self.line_starts[mid] <= pos:
                lo = mid
            else:
                hi = mid - 1
        return lo + 1

    def in_test(self):
        return self.file_test or any(b[2] for b in self.stack)

    def attribute(self, i):
        """At '#': consume one attribute. Returns the next index, or None if not an attribute."""
        tokens, j = self.tokens, i + 1
        inner = j < len(tokens) and tokens[j][0] == "!"
        j += 1 if inner else 0
        if j >= len(tokens) or tokens[j][0] != "[":
            return None
        end = _match(tokens, j, "[", "]")
        attr = self.code[tokens[j][1] + 1:tokens[end][1]]
        if not inner:
            self.pending_attrs.append((attr, self.line_of(tokens[i][1])))
        elif _is_test_module_cfg(attr) and not self.stack:
            self.file_test = True  # inner attributes apply to the enclosing item (here: the file)
        return end + 1

    def cfg_macro(self, i):
        tokens, pos = self.tokens, self.tokens[i][1]
        has_args = i + 1 < len(tokens) and tokens[i + 1][0] == "("
        end = _match(tokens, i + 1, "(", ")") if has_args else i
        if re.search(r"\btest\b", self.code[pos:tokens[end][1] + 1]) and not self.in_test():
            self.result.cfg_violations.append({"line": self.line_of(pos), "kind": "cfg!(test)"})
        return end + 1

    def take_attrs(self, tok):
        """Attach pending outer attributes to the item starting at tok; flag test cfgs."""
        if not self.pending_attrs or tok in _SKIP_MODIFIERS or tok in ("(", ")"):
            return None
        in_test = self.in_test()
        for attr, line in self.pending_attrs:
            if in_test or not _attr_is_test_cfg(attr):
                continue
            if not (tok == "mod" and _is_test_module_cfg(attr)):
                self.result.cfg_violations.append({"line": line, "kind": "cfg(test) outside a test module"})
        attrs = [a[0] for a in self.pending_attrs]
        self.pending_attrs = []
        return attrs

    def item(self, i, tok, prev, attrs):
        """fn / mod / impl / trait headers. Returns (next index, prev) or None."""
        tokens, pos = self.tokens, self.tokens[i][1]
        if tok == "fn" and i + 1 < len(tokens) and re.match(r"[A-Za-z_]", tokens[i + 1][0]):
            name = tokens[i + 1][0]
            is_test = bool(attrs) and any(re.match(r"\s*(tokio::)?test\b", a) for a in attrs)
            j = _signature_end(tokens, i + 2)
            if j < len(tokens) and tokens[j][0] == "{":
                self.pending_item = ("fn", "fn " + name, is_test, self.line_of(pos), name)
            return j, name
        if tok == "mod" and prev in _ITEM_PREV and i + 1 < len(tokens):
            name = tokens[i + 1][0]
            is_test = bool(attrs) and any(_is_test_module_cfg(a) for a in attrs)
            self.pending_item = ("mod", "mod " + name, is_test, self.line_of(pos), name)
            return i + 2, name
        if tok in ("impl", "trait") and prev in _ITEM_PREV:
            j = _signature_end(tokens, i + 1)
            header = " ".join(self.code[pos:tokens[j][1]].split()) if j < len(tokens) else tok
            self.pending_item = (tok, header, False, self.line_of(pos), None)
            return j, tok
        return None

    def close(self, pos):
        kind, label, test, start, name = self.stack.pop()
        end_line = self.line_of(pos)
        outer_test = self.in_test()
        if kind == "fn":
            qual = "::".join([b[1] for b in self.stack if b[1]] + [label])
            self.result.functions.append({"name": name, "qualname": qual, "start": start, "end": end_line,
                                          "lines": end_line - start + 1, "test": test or outer_test})
        elif kind == "mod" and test and not outer_test:
            self.result.test_modules.append({"name": name, "start": start, "end": end_line,
                                             "lines": end_line - start + 1})

    def run(self):
        i, prev = 0, None
        while i < len(self.tokens):
            tok, pos = self.tokens[i]
            nxt = self.attribute(i) if tok == "#" else (self.cfg_macro(i) if tok == "cfg!" else None)
            if nxt is not None:
                i, prev = nxt, "]"
                continue
            step = self.item(i, tok, prev, self.take_attrs(tok))
            if step:
                i, prev = step
                continue
            if tok == "{":
                self.stack.append(self.pending_item or ("block", None, False, self.line_of(pos), None))
                self.pending_item = None
            elif tok == "}" and self.stack:
                self.close(pos)
            elif tok == ";":
                self.pending_item = None
            prev, i = tok, i + 1
        return self.result


def scan(text, test_file=False):
    return _Walker(strip(text), test_file).run()


def _signature_end(tokens, j):
    """Index of the `{` or `;` that ends an item header, outside () and []."""
    depth = 0
    while j < len(tokens) and not (depth == 0 and tokens[j][0] in ("{", ";")):
        depth += {"(": 1, "[": 1, ")": -1, "]": -1}.get(tokens[j][0], 0)
        j += 1
    return j


def _match(tokens, start, open_tok, close_tok):
    depth = 0
    for k in range(start, len(tokens)):
        if tokens[k][0] == open_tok:
            depth += 1
        elif tokens[k][0] == close_tok:
            depth -= 1
            if depth == 0:
                return k
    return len(tokens) - 1
