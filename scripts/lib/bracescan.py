"""Function spans for brace languages: Dart, TypeScript/JavaScript, Go, Swift, Kotlin, Java.

Conservative, not a parser. bracelex blanks comments and literals (interpolated code,
Swift raw-string `\\#(...)` included, stays visible as a `( ... )` group); this pass walks
the brackets. The header of a `{` is the text before it, back to the previous `;`, `,`,
`{` or `}` at the same nesting. Default: every brace block is measured as a function
span. It is skipped only when its header is positively identified as a container (a
language's own container keyword outside parenthesis groups, Go `type X`, Java anonymous
class, Kotlin object expression), a type literal (TypeScript type position, Go
`struct`/`interface`), or a language's own control block nested inside an already
measured span. A control header directly in a class-like body is no statement: the file
is unparseable. A recognized function, method, constructor, accessor or closure keeps
its name; any other block (object or collection literal, quoted or computed method,
label, top-level control block, ...) is a span named after its assignment or property,
else `<block>` (sizes numbers repeats in order). Such spans do not enter the qualified
names of what they contain. Expression bodies after `=>` (and Java `->`, Kotlin
`fun ... =`) end at the next `;`, `,` or closing bracket of their level.

The net (independent of classification): every skipped block reports the lines inside it
that no measured or skipped descendant covers as a span `<qualname>::<body>` with that
line count, so the function limits apply to whatever a wrong classification skipped.
Each line inside a skipped block is counted by exactly one innermost span (a `<body>` or a
measured descendant); an enclosing measured span still counts it as well.

A `return` outside every span is an extra net: the file is unparseable. Anything that
does not lex or balance raises bracelex.Unparseable: the file is then a hard
`unmeasured:` finding, never compliant. A span starts at the header's first line and
ends at the closing line.
"""

import re

from .bracelex import Unparseable, strip

LANGS = ("dart", "ts", "js", "go", "swift", "kotlin", "java")
LINE_BOUNDARY = ("go", "swift", "kotlin")  # newline ends a statement outside brackets
_CONTROL_BASE = ("else", "if", "for", "while", "do", "switch", "try", "catch", "finally", "case", "return", "throw",
                 "await")
_CONTROL_EXTRA = {"dart": (), "ts": (), "js": (), "go": ("defer", "select"), "swift": ("guard", "repeat", "defer"),
                  "kotlin": ("when",), "java": ("synchronized",)}
_CONTAINER_EXTRA = {"dart": ("extension", "mixin"), "ts": ("namespace", "module"), "js": (), "go": (),
                    "swift": ("struct", "protocol", "actor", "extension"), "kotlin": ("object",), "java": ("record",)}


def _control_re(lang):
    words = "|".join(_CONTROL_BASE + _CONTROL_EXTRA[lang])
    return re.compile(r"^(?:%s)\b|^default\s*:$" % words + (r"|^on\s+[A-Za-z_$]" if lang == "dart" else ""))


_CONTROL = dict((lang, _control_re(lang)) for lang in LANGS)
_CONTROL_WORDS = dict((lang, set(_CONTROL_BASE + _CONTROL_EXTRA[lang] + ("default",))) for lang in LANGS)
_CONTAINER = dict((lang, re.compile(r"(?<![\w$.])(%s)\s+([A-Za-z_$][\w$]*)" % "|".join(
    ("class", "interface", "enum") + _CONTAINER_EXTRA[lang]))) for lang in LANGS)
_EXPRESSION = re.compile(r"^(?:if|else|when|switch|try|catch|finally)\b")
_NAMESPACE = ("namespace", "module")  # TypeScript: may hold executable statements
# JS/TS: `word(params) {` cannot start a statement for these words, so it is a method
# (iterator `return()`, thenable `catch()`); `catch(e) {` is a statement only after try (T-1).
_JS_METHOD_WORDS = ("return", "throw", "do", "try", "finally", "else", "case", "default", "await", "catch")
_GO_TYPE = re.compile(r"^type\s+(\w+)\b")
_SUFFIX = re.compile(r"^\s*(?:async\*?|sync\*)?\s*(?:(?::|->)[^=]*|(?:re)?throws\b[^=]*|where\b.*)?$")
_IDENT = re.compile(r"([A-Za-z_$][\w$]*)\s*(?:<[^()]*>)?\s*$")
_SWIFT_ACCESSOR = re.compile(r"^(?:(?:mutating|nonmutating)\s+)?(get|set|willSet|didSet|_read|_modify)"
                             r"(?:\s*\(\s*\w+\s*\))?(?:\s+(?:async|throws|rethrows))*$")
_PROPERTY = re.compile(r"\b(?:var|let|val)\s+([A-Za-z_]\w*)\s*:\s*[^=]+$")
_ASSIGNED = re.compile(r"\b(?:var|let|val)\s+([A-Za-z_]\w*)\s*(?::[^=]*)?=\s*$")
_TS_TYPE_END = re.compile(r"(?:[:<|&]|\b(?:extends|keyof|typeof|in|as|satisfies|is|infer|readonly|implements))$")
_RETURN = re.compile(r"(?<![\w$@.])return(?![\w$])")
_SUPERTYPES = re.compile(r"\b(?:class|interface|mixin|enum|record)\s+[\w$]+.*\b(?:implements|extends|with|on)\b", re.S)
_KOTLIN_EXPR = re.compile(r"\bfun\b[^=]*\)\s*(?::\s*[^=]*)?$")


def _last_group(header):
    """(text before the last top-level (...) group, text after it), or None."""
    depth, close = 0, None
    for k in range(len(header) - 1, -1, -1):
        ch = header[k]
        if ch == ")":
            if depth == 0:
                close = k
            depth += 1
        elif ch == "(":
            depth -= 1
            if depth == 0 and close is not None:
                return header[:k], header[close + 1:]
    return None


def _explicit(header, lang):
    """Name of a function declared with a keyword or arrow, or None."""
    if lang == "go" and re.search(r"\bfunc\b", header):
        m = re.search(r"\bfunc\s+(?:\([^)]*\)\s*)?(\w+)", header)
        return m.group(1) if m else "<anon>"
    if lang == "kotlin":
        m = re.search(r"\bfun\s+(?:<[^>]*>\s*)?(?:[\w.]+\.)?(\w+)\s*\(", header)
        if m or re.search(r"\bfun\b", header) or header == "init":
            return m.group(1) if m else ("init" if header == "init" else "<anon>")
    if lang == "swift":
        m = re.search(r"\bfunc\s+([^\s(<]+)", header) or re.search(r"\b(init|subscript)\??\s*(?:<[^>]*>)?\s*\(", header)
        if m or header == "deinit":
            return m.group(1) if m else "deinit"
        m = _SWIFT_ACCESSOR.match(header)
        if m:
            return m.group(1)
    if lang in ("ts", "js"):
        m = re.search(r"\bfunction\b\s*\*?\s*([\w$]*)", header)
        if m:
            return m.group(1) or "<anon>"
    if lang in ("ts", "js", "dart") and header.endswith("=>") or lang == "java" and header.endswith("->"):
        m = re.search(r"([\w$]+)\s*=\s*(?:async\s*)?(?:\([^()]*\)|[\w$]+)\s*(?::[^=]+)?(?:=>|->)$", header)
        return m.group(1) if m else _callable_name(header[:-2].rstrip()) or "<anon>"
    if lang == "dart":
        m = re.search(r"\bget\s+(\w+)$", header)
        if m:
            return m.group(1)
    return None


def _callable_name(header):
    """Name for a header shaped like `name(params) [suffix]`; '<anon>' for `(params)`; None otherwise."""
    group = _last_group(header)
    if group is None:
        return None
    before, after = group
    if not _SUFFIX.match(after):
        return None
    m = _IDENT.search(before)
    if not m:
        return "<anon>" if not before.strip() or before.rstrip()[-1:] in "=(,:!?&|" else None
    return m.group(1)


_TS_ALIAS = re.compile(r"(?:^|\s)type\s+[A-Za-z_$][\w$]*\s*(?:<.*>)?\s*=$")
_TS_AMBIENT = re.compile(r"^(?:export\s+)?declare\s+(?:global|module\s+([\"'])\s*\1)$")
_LABEL = re.compile(r"^[A-Za-z_$][\w$]*\s*:$")
_ASSIGN_NAME = re.compile(r"([A-Za-z_$][\w$]*)\s*(?::[^=]*)?=(?![=>])[^=]*$")
_PROP_NAME = re.compile(r"([A-Za-z_$][\w$]*)\s*:$")


def classify(header, lang, parent="root", in_span=False, prev=None):
    """('fn', name) | ('span', name) | ('container', name) | ('namespace', name) | ('type', None)
    | ('block', None) for the header before a `{`. parent is the kind of the enclosing frame;
    in_span says whether an enclosing frame is already measured; prev is the first word of
    the sibling block that closed just before (no `;` or `,` since). 'span' is measured like
    'fn' but stays out of qualified names. Only positively identified blocks are not
    measured; a skipped block still reports its uncovered lines (the net, see _Walker.net)."""
    header = " ".join(header.split())
    kind, name = _identify(header, lang, parent, prev)
    if kind == "control":
        if parent == "container" and _statement(header, lang):  # a TS namespace is kind 'namespace'
            raise Unparseable("control statement %r directly in a class-like body" % header[:40])
        return ("block", None) if in_span else ("span", _span_name(header, lang))
    if kind is None:
        return "span", _span_name(header, lang)
    return kind, name


def _statement(header, lang):
    """A control header that can only start a statement. `val x = when (y) {` is an expression;
    Kotlin and Swift if/when/switch/try (and their else/catch/finally) can be property initializers."""
    if not _CONTROL[lang].match(header):
        return False
    return not (lang in ("kotlin", "swift") and _EXPRESSION.match(header))


def _outside_groups(header):
    """header with the contents of every (...) group removed."""
    out, depth = [], 0
    for ch in header:
        if ch == ")":
            depth -= 1
        if depth <= 0:
            out.append(ch)
        if ch == "(":
            depth += 1
    return "".join(out)


def _js_keyword_method(header, prev):
    """A JS/TS method named like a control keyword: `return() {`, or `catch(x) {` not after try."""
    word = _callable_name(header)
    return word in _JS_METHOD_WORDS and header.startswith(word) and not (word == "catch" and prev in ("try",))


def _identify(header, lang, parent, prev=None):
    """(kind, name) when the header is positively identified, (None, None) otherwise."""
    control = _CONTROL[lang].match(header)
    if control and lang in ("ts", "js") and _js_keyword_method(header, prev):
        return "fn", _callable_name(header)
    if lang == "ts" and not control and not _LABEL.match(header) and \
            (_TS_TYPE_END.search(header) or _TS_ALIAS.search(header)):  # `label: {` is code, never a type
        return "type", None
    name = _explicit(header, lang)
    if name:
        return "fn", name
    if control:
        return "control", None
    m = _CONTAINER[lang].search(_outside_groups(header))
    if m:
        return ("namespace" if m.group(1) in _NAMESPACE else "container"), m.group(2)
    if lang == "go" and _GO_TYPE.match(header):
        return "container", _GO_TYPE.match(header).group(1)
    if lang == "kotlin" and re.search(r"\bcompanion\s+object$|\bobject\s*:", header):
        return "container", "<object>"
    if lang == "java" and re.search(r"\bnew\s+[\w.<>]+\s*\([^)]*\)$", header):
        return "container", "<anon>"
    if lang == "ts" and _TS_AMBIENT.match(header):
        return "namespace", "<ambient>"
    if lang == "go" and re.search(r"\b(?:struct|interface)$", header):
        return "type", None
    if lang in ("java", "ts", "js") and header == "static" or lang == "java" and not header and parent == "container":
        return "fn", "<static>" if header else "<init>"
    if lang in ("swift", "kotlin"):
        return _closure_or_property(header, lang)
    name = _callable_name(header)
    if name and name not in _CONTROL_WORDS[lang]:
        return "fn", name
    return None, None


def _span_name(header, lang):
    """Name of a measured block that is not a recognized function: its callable shape,
    assignment target or property name, else `<block>`."""
    heads = [header.split(" : ", 1)[0]] if lang == "dart" else []  # constructor initializer list
    for head in heads + [header]:
        name = _callable_name(head)
        if name and name != "<anon>" and name not in _CONTROL_WORDS[lang]:
            return name
    m = _ASSIGN_NAME.search(header) or _PROP_NAME.search(header)
    return m.group(1) if m else "<block>"


def _closure_or_property(header, lang):
    """Kotlin/Swift: properties, assigned closures, and every other brace that is no control
    block or `when` branch is a closure (argument or trailing lambda): measured, never skipped."""
    m = _PROPERTY.search(header) or _ASSIGNED.search(header)
    if m:
        return "fn", m.group(1)
    if lang == "kotlin" and header.endswith("->"):
        return "control", None  # a `when` branch body
    word = re.search(r"([A-Za-z_]\w*)\s*$", header)
    name = _callable_name(header)
    if (word and word.group(1) in _CONTROL_WORDS[lang]) or name in _CONTROL_WORDS[lang]:
        return "control", None
    return "fn", name or (word.group(1) if word else "<closure>")


class _Walker(object):
    """Bracket walk over blanked code; collects function spans."""

    def __init__(self, code, lang):
        self.code, self.lang = code, lang
        self.stack = [{"open": None, "boundary": 0, "kind": "root", "name": None, "cover": []}]
        self.arrows = []  # pending expression bodies: (level, name, start line, qual prefix)
        self.functions = []
        self.line = 1

    def header(self, end):
        return self.code[self.stack[-1]["boundary"]:end]

    def start_line(self, end):
        start = self.stack[-1]["boundary"]
        text = self.code[start:end]
        lead = len(text) - len(text.lstrip())
        return self.line - self.code.count("\n", start + lead, end)

    def qual(self):
        return [b["name"] for b in self.stack if b["kind"] in ("fn", "container", "namespace") and b["name"]]

    def open_brace(self, pos):
        header = self.header(pos)
        kind, name = classify(header, self.lang, self.stack[-1]["kind"], self.in_function(),
                              self.stack[-1].get("last"))
        word = re.match(r"\s*([A-Za-z_$][\w$]*)", header)
        self.stack.append({"open": "{", "boundary": pos + 1, "kind": kind, "name": name, "word": word and word.group(1),
                           "start": self.start_line(pos), "qual": self.qual(), "cover": []})

    def close(self, ch, pos):
        want = {"}": "{", ")": "(", "]": "["}[ch]
        self.end_arrows(len(self.stack), self.line)  # expression bodies inside this bracket end with it
        top = self.stack.pop() if len(self.stack) > 1 else None
        if top is None or top["open"] != want:
            raise Unparseable("unbalanced %r at line %d" % (ch, self.line))
        if top["kind"] in ("fn", "span"):
            self.functions.append({"name": top["name"], "qual": top["qual"] + [top["name"]],
                                   "start": top["start"], "end": self.line})
        elif ch == "}":
            self.net(top)
        if ch == "}":
            self.cover(len(self.stack) - 1, top["start"], self.line)
        if ch == "}" and top["kind"] != "type":  # a type literal is part of the header that follows
            self.stack[-1]["boundary"] = pos + 1
            self.stack[-1]["last"] = top.get("word")

    def end_arrows(self, level, line):
        while self.arrows and self.arrows[-1][0] >= level:
            lvl, name, start, qual = self.arrows.pop()
            self.functions.append({"name": name, "qual": qual + [name], "start": start, "end": line})
            self.cover(lvl - 1, start, line)

    def cover(self, index, start, end):
        """Lines start..end are measured or netted: covered for the nearest enclosing brace frame."""
        while self.stack[index]["open"] not in (None, "{"):
            index -= 1
        self.stack[index]["cover"].append((start, end))

    def net(self, top):
        """A skipped block (container, type, control): its lines that no descendant covers
        are a span `<body>` under its qualified name, whatever the classification was."""
        lines = set(range(top["start"], self.line + 1))
        for start, end in top["cover"]:
            lines.difference_update(range(start, end + 1))
        if lines:
            own = [top["name"]] if top["kind"] in ("container", "namespace") and top["name"] else []
            self.functions.append({"name": "<body>", "qual": top["qual"] + own + ["<body>"], "start": top["start"],
                                   "end": self.line, "lines": len(lines)})

    def arrow(self, pos, width):
        """An expression body begins after `=>` / `->` / Kotlin `=` unless a `{` follows."""
        rest = self.code[pos + width:pos + width + 200].lstrip()
        if rest.startswith("{"):
            return
        header = self.header(pos + width).strip()
        name = _explicit(header, self.lang) if width == 2 else None
        if width == 1:
            m = re.search(r"\bfun\s+(?:<[^>]*>\s*)?(?:[\w.]+\.)?(\w+)\s*\(", header)
            name = m.group(1) if m else None
        if name:
            self.arrows.append((len(self.stack), name, self.start_line(pos), self.qual()))

    def boundary(self, pos):
        self.end_arrows(len(self.stack), self.line)
        self.stack[-1]["boundary"] = pos + 1
        self.stack[-1]["last"] = None

    def in_generic(self, pos):
        """A `,` inside unclosed `<...>` type arguments (Map<K, V>) or a class/interface
        `implements`/`extends`/`with` list does not end the header; in Kotlin and Swift a `,`
        outside a `(`/`[` group never does (inheritance lists, `if let a, let b`, `when`
        alternatives)."""
        if self.lang == "go":
            return False
        if self.lang in ("kotlin", "swift") and self.stack[-1]["open"] in (None, "{"):
            return True
        header = re.sub(r"=>|->|<=|>=", "  ", self.header(pos))
        return header.count("<") > header.count(">") or bool(_SUPERTYPES.search(header))

    def in_function(self):
        return bool(self.arrows) or any(b["kind"] in ("fn", "span") for b in self.stack)

    def step(self, ch, pos):
        code = self.code
        if ch == "r" and _RETURN.match(code, pos) and not self.in_function() and not self._method_header(pos):
            raise Unparseable("`return` outside every measured span at line %d (unsupported construct)"
                              % self.line)
        if ch == "{":
            self.open_brace(pos)
        elif ch in "([":
            self.stack.append({"open": ch, "boundary": pos + 1, "kind": "group", "name": None})
        elif ch in ")]}":
            self.close(ch, pos)
        elif ch == ";" or ch == "," and not self.in_generic(pos):
            self.boundary(pos)
        elif ch == "\n":
            if self.lang in LINE_BOUNDARY and self.stack[-1]["open"] in (None, "{") and not self._continues(pos):
                self.boundary(pos)
            self.line += 1
        elif code.startswith("=>", pos) and self.lang in ("dart", "ts", "js") or \
                code.startswith("->", pos) and self.lang == "java":
            self.arrow(pos, 2)
            return 2
        elif ch == "=" and self.lang == "kotlin" and code[pos + 1:pos + 2] != "=" and \
                code[pos - 1:pos] not in "=!<>+-*/%" and _KOTLIN_EXPR.search(self.header(pos)):
            self.arrow(pos, 1)
        return 1

    def _method_header(self, pos):
        """JS/TS `return(params) {` in a class body is a method header (T-1), not a statement."""
        if self.lang not in ("ts", "js") or self.stack[-1]["kind"] != "container":
            return False
        k, depth = pos + len("return"), 0
        while k < len(self.code) and self.code[k] in " \t\n":
            k += 1
        if self.code[k:k + 1] != "(":
            return False
        for k in range(k, len(self.code)):
            depth += {"(": 1, ")": -1}.get(self.code[k], 0)
            if depth == 0:
                return bool(re.match(r"\s*(?::[^;{}=]*)?\{", self.code[k + 1:k + 400]))
        return False

    def _continues(self, pos):
        """A line ending in an operator or a next line starting with `.`/operator continues the statement."""
        before = self.code[:pos].rstrip()[-2:]
        after = self.code[pos + 1:pos + 80].lstrip()[:2]
        return before[-1:] in ("=", "(", ",", ".", ":", "+", "-", "*", "|", "&") or after[:1] in (".", "?", ":") \
            or after == "->" or after[:1] in ("+", "*", "|", "&") and after != "*/"

    def run(self):
        pos, n = 0, len(self.code)
        while pos < n:
            pos += self.step(self.code[pos], pos)
        self.end_arrows(1, self.line)
        if len(self.stack) != 1:
            raise Unparseable("unclosed %r at end of file" % self.stack[-1]["open"])
        return self.functions


def scan(text, lang):
    """List of {name, qualname, start, end, lines}; raises Unparseable."""
    if lang not in LANGS:
        raise ValueError(lang)
    out = []
    for fn in _Walker(strip(text, lang), lang).run():
        out.append({"name": fn["name"], "qualname": "::".join(fn["qual"]), "start": fn["start"],
                    "end": fn["end"], "lines": fn.get("lines", fn["end"] - fn["start"] + 1)})
    return out
