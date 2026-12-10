"""Comment and literal blanking for brace languages (Dart, TypeScript/JavaScript, Go,
Swift, Kotlin, Java), used by bracescan. Conservative: anything it cannot lex with
certainty (an unterminated literal or comment, an ambiguous regex literal) raises
Unparseable, and the file is then reported as unmeasured instead of compliant.
"""

import re


_CHAR = re.compile(r"'(\\(?:u\{?[0-9A-Fa-f]+\}?|x[0-9A-Fa-f]{2}|U[0-9A-Fa-f]{8}|[0-7]{1,3}|.)|[^'\\\n])'")


class Unparseable(Exception):
    pass


NESTED_COMMENTS = {"dart", "swift", "kotlin"}
_REGEX_PREV = set("(,=:[!&|?{};+-*%<>~^") | {"return", "typeof", "instanceof", "in", "of", "new", "delete",
                                              "void", "throw", "case", "do", "else", "yield", "await", None}


class Lexer(object):
    """Blanks comments and literal contents (newlines kept, length kept)."""

    def __init__(self, text, lang):
        self.text, self.lang, self.n = text, lang, len(text)
        self.out = list(text)
        self.prev = None  # previous significant token (JS regex decision)

    def blank(self, a, b):
        for k in range(a, b):
            if self.out[k] != "\n":
                self.out[k] = " "

    def fail(self, i, what):
        raise Unparseable("%s at line %d" % (what, self.text.count("\n", 0, i) + 1))

    def run(self):
        end = self.code(0, None)
        if end < self.n:
            self.fail(end, "unbalanced closing bracket")
        return "".join(self.out)

    def code(self, i, stop):
        """Lex code from i until the bracket `stop` closes at depth 0 (None: end of text)."""
        depth = 0
        while i < self.n:
            ch = self.text[i]
            if ch in "([{":
                depth += 1
            elif ch in ")]}":
                if depth == 0:
                    if stop is None:
                        return i
                    if ch != stop:
                        self.fail(i, "mismatched bracket")
                    return i
                depth -= 1
            nxt = self.literal(i)
            if nxt is not None:
                i = nxt
                continue
            if not ch.isspace():
                m = re.match(r"[A-Za-z_$][A-Za-z0-9_$]*", self.text[i:i + 64])
                self.prev = m.group(0) if m else ch
                i += len(m.group(0)) if m else 1
                continue
            i += 1
        if stop is not None:
            self.fail(i, "unterminated interpolation")
        return i

    def literal(self, i):
        """If a comment or literal starts at i, blank it and return the index after it."""
        text, lang = self.text, self.lang
        two = text[i:i + 2]
        if two == "//":
            j = text.find("\n", i)
            j = self.n if j < 0 else j
            self.blank(i, j)
            return j
        if two == "/*":
            return self.block_comment(i)
        ch = text[i]
        if ch == "/" and lang in ("ts", "js") and self.prev in _REGEX_PREV:
            return self.regex(i)
        if lang == "dart" and ch == "r" and text[i + 1:i + 2] in ("'", '"') and not self.ident_before(i):
            return self.string(i + 1, raw=True, start=i)
        if lang == "swift" and ch == "#" and re.match(r'#+"', text[i:i + 20]):
            return self.swift_raw(i)
        if ch in "'\"`":
            return self.string(i, raw=False, start=i)
        return None

    def ident_before(self, i):
        return i > 0 and (self.text[i - 1].isalnum() or self.text[i - 1] in "_$")

    def block_comment(self, i):
        depth, j = 1, i + 2
        nested = self.lang in NESTED_COMMENTS
        while j < self.n and depth:
            if nested and self.text.startswith("/*", j):
                depth, j = depth + 1, j + 2
            elif self.text.startswith("*/", j):
                depth, j = depth - 1, j + 2
            else:
                j += 1
        if depth:
            self.fail(i, "unterminated block comment")
        self.blank(i, j)
        return j

    def regex(self, i):
        j, in_class = i + 1, False
        while j < self.n:
            c = self.text[j]
            if c == "\n":
                self.fail(i, "ambiguous '/' (regex literal or division)")
            if c == "\\":
                j += 2
                continue
            if c == "[":
                in_class = True
            elif c == "]":
                in_class = False
            elif c == "/" and not in_class:
                break
            j += 1
        else:
            self.fail(i, "unterminated regex literal")
        j += 1
        while j < self.n and self.text[j].isalpha():
            j += 1
        self.blank(i + 1, j)
        self.prev = "regex"
        return j

    def string(self, i, raw, start):
        """Blank a string literal's text. Interpolated code (`${...}`, Swift `\\(...)`) stays
        visible as a `( ... )` group so the walker measures closures inside it (R-3)."""
        text, lang = self.text, self.lang
        q = text[i]
        if lang == "go" and q == "`":
            raw = True
        if lang == "go" and q == "'" or lang in ("java", "kotlin") and q == "'":
            return self.char_literal(i)
        triple = text[i:i + 3] == q * 3 and q != "`" and lang in ("dart", "kotlin", "swift", "java")
        close = q * 3 if triple else q
        multiline = triple or q == "`"
        j, seg = i + len(close), start + 1
        while j < self.n:
            if text.startswith(close, j):
                self.blank(seg, j)
                self.prev = "string"
                return j + len(close)
            c = text[j]
            if c == "\n" and not multiline:
                self.fail(i, "unterminated string")
            if c == "\\" and not raw and not (lang == "kotlin" and triple):
                if lang == "swift" and text[j + 1:j + 2] == "(":
                    self.blank(seg, j + 1)
                    j = seg = self.code(j + 2, ")") + 1
                    continue
                j += 2
                continue
            if not raw and c == "$" and text[j + 1:j + 2] == "{" and lang in ("dart", "kotlin", "ts", "js"):
                self.blank(seg, j + 1)
                self.out[j + 1] = "("
                end = self.code(j + 2, "}")
                self.out[end] = ")"
                j = seg = end + 1
                continue
            j += 1
        self.fail(i, "unterminated string")

    def char_literal(self, i):
        m = _CHAR.match(self.text[i:i + 16])
        if not m:
            self.fail(i, "bad character literal")
        self.blank(i + 1, i + m.end() - 1)
        self.prev = "string"
        return i + m.end()

    def swift_raw(self, i):
        """Swift extended-delimiter string `#"..."#` (any number of `#`). Interpolation with
        the matching number of hashes, `\\#(...)`, is code: it stays visible as a `( ... )`
        group like `\\(...)` in a plain string (F-1)."""
        hashes = re.match(r"#+", self.text[i:]).group(0)
        q = i + len(hashes)
        triple = self.text[q:q + 3] == '"""'
        close = ('"""' if triple else '"') + hashes
        interp = "\\" + hashes + "("
        j, seg = q + (3 if triple else 1), q + 1
        while j < self.n:
            if self.text.startswith(close, j):
                self.blank(seg, j)
                self.prev = "string"
                return j + len(close)
            if self.text.startswith(interp, j):
                self.blank(seg, j + len(interp) - 1)
                j = seg = self.code(j + len(interp), ")") + 1
                continue
            if self.text[j] == "\n" and not triple:
                break
            j += 1
        self.fail(i, "unterminated raw string")


def strip(text, lang):
    return Lexer(text, lang).run()
