"""G-16 / R-3 / F-1 / S-1..S-3 function limits in every product language (including type
braces, assigned and trailing closures, closures inside string interpolation, unusual
headers and unidentified blocks, which are measured by default, and the
classification-independent `<body>` net of skipped blocks); G-15 live-task records only;
G-3 review coverage of current tools and authority paths."""

import os
import unittest
from unittest import mock

import helpers
from lib import bracescan, reviews, sizes

BODY = "  x = x + 1;\n"


def make(lang, n):
    """A file with one production function of about n lines in lang."""
    body = BODY * (n - 2)
    return {
        "dart": ("lib/a.dart", "int f(int x) {\n%s}\n" % body),
        "ts": ("src/a.ts", "export function f(x: number): number {\n%s}\n" % body),
        "js": ("src/a.mjs", "export const f = (x) => {\n%s};\n" % body),
        "go": ("cmd/a.go", "package main\n\nfunc f(x int) int {\n%s}\n" % body.replace(";", "")),
        "swift": ("Sources/a.swift", "func f(_ x: Int) -> Int {\n%s}\n" % body.replace(";", "")),
        "kotlin": ("src/A.kt", "fun f(x: Int): Int {\n%s}\n" % body.replace(";", "")),
        "java": ("src/A.java", "class A {\n  int f(int x) {\n%s  }\n}\n" % body),
    }[lang]


def named(found):
    """Spans other than the `<body>` net of skipped blocks."""
    return [f for f in found if f["name"] != "<body>"]


def levels(lang, n):
    path, text = make(lang, n)
    return {f["key"]: f["level"] for f in sizes.scan_file(path, text.encode()) if f["kind"] == "function"}


class FunctionLimitTests(unittest.TestCase):
    def test_soft_and_hard_crossings_in_every_brace_language(self):
        for lang in ("dart", "ts", "js", "go", "swift", "kotlin", "java"):
            with self.subTest(lang=lang):
                self.assertEqual(levels(lang, 60), {})
                self.assertEqual(list(levels(lang, 100).values()), ["soft"])
                self.assertEqual(list(levels(lang, 200).values()), ["hard"])

    def test_test_files_get_test_limits(self):
        text = "void main() {\n%s}\n" % (BODY * 198)
        found = [f for f in sizes.scan_file("test/a_test.dart", text.encode()) if f["kind"] == "function"]
        self.assertEqual([(f["level"], f["limit"]) for f in found], [("soft", 150)])

    def test_unparseable_file_is_a_hard_unmeasured_finding(self):
        for path, text in (("lib/a.dart", "int f() {\n  return 'open string;\n}\n"),
                           ("src/a.ts", "function f() {\n  return 1;\n"),
                           ("tools/a.py", "def f(:\n  pass\n")):
            found = {f["key"]: f["level"] for f in sizes.scan_file(path, text.encode())}
            self.assertEqual(found.get("unmeasured:" + path), "hard", path)

    def test_language_without_function_measurement_is_reported_unmeasured(self):
        found = sizes.scan_file("scripts/x.sh", b"#!/bin/sh\necho hi\n")
        self.assertEqual([f["level"] for f in found if f["kind"] == "unmeasured"], ["unmeasured"])

    def test_scanner_ignores_braces_in_literals_comments_and_templates(self):
        text = ("// } {\nconst s = `a ${ {b: 1}.b } }`;\nconst r = /[}{]/g;\nfunction f() {\n  return '}';\n}\n")
        found = [(f["name"], f["lines"]) for f in named(bracescan.scan(text, "ts"))]
        self.assertEqual(found, [("<block>", 1), ("f", 3)])  # the literal in the template is code

    def test_expression_bodies_are_measured(self):
        text = "int f(int x) =>\n" + "    x +\n" * 199 + "    1;\n"
        found = bracescan.scan(text, "dart")
        self.assertEqual([(f["name"], f["lines"]) for f in found], [("f", 201)])

    def test_repository_brace_sources_all_parse(self):
        langs = dict((ext, lang) for ext, lang in sizes.CODE_EXT.items() if lang in bracescan.LANGS)
        out = helpers.git(helpers.REPO, "ls-files")
        for path in out.splitlines():
            lang = langs.get(os.path.splitext(path)[1])
            if lang:
                with open(os.path.join(helpers.REPO, path), encoding="utf-8") as handle:
                    bracescan.scan(handle.read(), lang)


INC, KT, SW = "  x++;\n" * 198, "    println(1)\n" * 198, "    print(1)\n" * 198
REVIEWER_SHAPES = {  # R-3: each was silently unmeasured on bd13103
    "ts object return type": ("src/a.ts", "export function f(): { x: number } {\n  let x = 0;\n" + INC +
                              "  return {x};\n}\n"),
    "kotlin assigned lambda": ("src/A.kt", "val f: () -> Unit = {\n" + KT + "}\n"),
    "swift assigned closure": ("Sources/a.swift", "let f = {\n" + SW + "}\n"),
    "ts closure in template": ("src/b.ts", "const s = `${(() => {\n  let x = 0;\n" + INC + "  return x;\n})()}`;\n"),
}
UNUSUAL_HEADERS = {
    "ts generic comma return": ("src/a.ts", "export function f(): Readonly<Record<string, string>> {\n" + INC + "}\n"),
    "ts generic constraint object": ("src/a.ts", "function f<T extends { id: string }>(x: T): T {\n" + INC +
                                     "  return x;\n}\n"),
    "ts union and promise objects": ("src/a.ts", "async function f(): Promise<{ a: 1 }> | { b: 2 } {\n" + INC + "}\n"),
    "ts arrow object return": ("src/a.ts", "const f = (): { a: number } => {\n" + INC + "  return {a: 1};\n};\n"),
    "ts method object return": ("src/a.ts", "class A {\n  m(): { a: number } {\n" + INC + "    return {a: 1};\n  }\n}\n"),
    "ts class static block": ("src/a.ts", "class A {\n  static {\n" + INC + "  }\n}\n"),
    "js closure in template": ("src/a.mjs", "const s = `a ${[1].map((v) => {\n" + INC + "  return v;\n})} b`;\n"),
    "dart closure in interpolation": ("lib/a.dart", "String s() => '${() {\n" + INC + "  return 1;\n}()}';\n"),
    "dart generic comma return": ("lib/a.dart", "Map<String, int> f() {\n" + INC + "  return {};\n}\n"),
    "java generic comma return": ("src/A.java", "class A {\n  Map<String, Integer> f() {\n" + INC +
                                  "    return null;\n  }\n}\n"),
    "java instance initializer": ("src/A.java", "class A {\n  int x;\n  {\n" + INC + "  }\n}\n"),
    "kotlin generic comma return": ("src/A.kt", "fun f(): Map<String, Int> {\n" + KT + "    return mapOf()\n}\n"),
    "kotlin by lazy": ("src/A.kt", "class A {\n    val x by lazy {\n" + KT + "        1\n    }\n}\n"),
    "kotlin lambda argument": ("src/A.kt", "val r = listOf(1).map({ v ->\n" + KT + "    v\n})\n"),
    "kotlin script trailing lambda": ("build.gradle.kts", "android {\n" + KT + "}\n"),
    "kotlin closure in template": ("src/A.kt", "val s = \"${run {\n" + KT + "    1\n}}\"\n"),
    "kotlin class with interfaces": ("src/A.kt", "class A : B(), C, D {\n    fun f() {\n" + KT + "    }\n}\n"),
    "swift class with protocols": ("S/a.swift", "final class A: NSObject, P {\n    func f() {\n" + SW + "    }\n}\n"),
    "swift typed closure": ("S/a.swift", "let f: () -> Void = {\n" + SW + "}\n"),
    "swift lazy closure": ("S/a.swift", "class A {\n    lazy var x: Int = {\n" + SW + "        return 1\n    }()\n}\n"),
    "swift top-level trailing closure": ("S/main.swift", "DispatchQueue.main.async {\n" + SW + "}\n"),
    "swift closure in interpolation": ("S/a.swift", "let s = \"\\([1].map { v in\n" + SW + "    return v\n})\"\n"),
    "swift brace on its own line": ("S/a.swift", "func f() -> Int\n{\n" + SW + "    return 1\n}\n"),
}


def hard_findings(path, text):
    return [f for f in sizes.scan_file(path, text.encode()) if f["level"] == "hard" and f["kind"] in
            ("function", "unmeasured")]


class ConstructCoverageTests(unittest.TestCase):
    """R-3: a missed construct can never appear compliant; it is measured or hard-unmeasured."""

    def test_reviewer_shapes_cross_the_hard_limit(self):
        for name, (path, text) in REVIEWER_SHAPES.items():
            with self.subTest(shape=name):
                found = [f for f in hard_findings(path, text) if f["kind"] == "function"]
                self.assertTrue(found, name)
                self.assertGreaterEqual(max(f["value"] for f in found), 200, found)

    def test_unusual_headers_are_measured(self):
        for name, (path, text) in UNUSUAL_HEADERS.items():
            with self.subTest(shape=name):
                self.assertTrue(hard_findings(path, text), name)

    def test_return_outside_any_recognized_function_is_hard_unmeasured(self):
        found = hard_findings("src/a.ts", "const ready = true;\nreturn;\n")
        self.assertEqual([f["key"] for f in found], ["unmeasured:src/a.ts"])

    def test_positively_identified_types_containers_and_nested_control_are_not_functions(self):
        cases = [("swift", "func f() {\n    if let a = x, let b = y {\n        print(a)\n    }\n}\n", ["f"]),
                 ("kotlin", "fun f(x: Int) {\n    when (x) {\n        1, 2 -> {\n            println(x)\n"
                            "        }\n    }\n}\n", ["f"]),
                 ("ts", "interface I {\n  m(): { a: number };\n}\nconst f = (x: Array<{ a: number }>) => x;\n", ["f"]),
                 ("ts", "export type T = {\n  a: Array<{ b: string }>;\n};\ndeclare global {\n  interface W { x: 1 }\n}\n",
                  []),
                 ("ts", "export type T = {\n  a: { b: string };\n};\nconst f = (x: { a: number }) => x.a;\n",
                  ["a", "x", "f"]),  # a bare `label: {` is never a type (S-2): over-measured
                 ("go", "package x\n\ntype T struct {\n\tA int\n}\n\nvar v struct {\n\tB int\n}\n", []),
                 ("dart", "class A extends B\n    implements C, D {\n  void m() {\n    if (x) {\n      y();\n    }\n  }\n}\n",
                  ["A::m"]),
                 ("java", "class A implements B, C {\n  void m() {\n    for (;;) {\n    }\n  }\n}\n", ["A::m"])]
        for lang, text, names in cases:
            with self.subTest(lang=lang, names=names):
                self.assertEqual([f["qualname"] for f in named(bracescan.scan(text, lang))], names)

    def test_data_literals_are_measured(self):
        """F-1: an unidentified block is measured (over-measurement is acceptable)."""
        cases = [("ts", "export const t = {\n" + "  a: 1,\n" * 200 + "};\nfunction g() {\n  return 1;\n}\n",
                  [("t", 202), ("g", 3)]),
                 ("go", "package x\n\nvar t = []int{\n" + "\t1,\n" * 200 + "}\n", [("t", 202)]),
                 ("dart", "const m = <String, int>{\n" + "  'a': 1,\n" * 200 + "};\n", [("m", 202)])]
        for lang, text, spans in cases:
            with self.subTest(lang=lang):
                self.assertEqual([(f["qualname"], f["lines"]) for f in named(bracescan.scan(text, lang))], spans)

    def test_type_braces_do_not_end_the_function_header(self):
        found = named(bracescan.scan("export function f(): { x: number } {\n  return {x: 1};\n}\n", "ts"))
        self.assertEqual([(f["name"], f["start"], f["end"]) for f in found], [("f", 1, 3)])


SOL_F1 = {  # F-1: both were silently unmeasured on f1600cf (no `return`, no hard finding)
    "js quoted object method": ("src/a.mjs", "const obj = {\n  \"f\"() {\n" + "    console.log(1);\n" * 198 +
                                "  }\n};\n", 200),
    "swift raw-string interpolation": ("S/a.swift", "let s = #\"\"\"\n\\#({\n" + "    print(1)\n" * 198 +
                                       "}())\n\"\"\"#\n", 200),
}
UNIDENTIFIED = {  # F-1: one return-free unidentified header per language, each must be measured in full
    "ts computed method": ("src/a.ts", "export const api = {\n  [key]() {\n" + INC + "  },\n};\n", 200),
    "ts top-level label": ("src/a.ts", "outer: {\n" + INC + "}\n", 200),
    "js top-level label": ("src/a.mjs", "outer: {\n" + INC + "}\n", 200),
    "dart initializer-list constructor": ("lib/a.dart", "class A {\n  final int y;\n  A(int x) : y = x {\n" + INC +
                                          "  }\n}\n", 200),
    "go package-level literal": ("cmd/a.go", "package main\n\nvar table = map[string]int{\n" +
                                 "\t\"a\": 1,\n" * 198 + "}\n", 200),
    "swift top-level control": ("S/main.swift", "if CommandLine.arguments.count > 1 {\n" + SW + "}\n", 200),
    "swift raw interpolation, two hashes": ("S/a.swift", "let s = ##\"\\##([1].map { v in\n" + SW +
                                            "    v\n})\"##\n", 200),
    "kotlin script top-level control": ("build.gradle.kts", "if (System.getenv(\"CI\") != null) {\n" + KT + "}\n",
                                        200),
    "java interface default method": ("src/I.java", "interface I {\n  default void f() {\n" + INC + "  }\n}\n", 200),
}


class UnidentifiedBlockTests(unittest.TestCase):
    """F-1: the full span is measured, or the file is a hard `unmeasured:` finding."""

    def assert_measured(self, name, path, text, lines):
        found = hard_findings(path, text)
        unmeasured = [f for f in found if f["kind"] == "unmeasured"]
        spans = [f["value"] for f in found if f["kind"] == "function"]
        self.assertTrue(unmeasured or (spans and max(spans) >= lines), "%s: %r" % (name, found))

    def test_sol_return_free_reproductions(self):
        for name, (path, text, lines) in SOL_F1.items():
            with self.subTest(shape=name):
                self.assertNotIn("return", text)
                self.assert_measured(name, path, text, lines)

    def test_unidentified_header_in_every_language_is_measured(self):
        self.assertEqual(set(sizes.CODE_EXT[os.path.splitext(p)[1]] for p, _, _ in UNIDENTIFIED.values()),
                         set(bracescan.LANGS))
        for name, (path, text, lines) in UNIDENTIFIED.items():
            with self.subTest(shape=name):
                self.assertNotIn("return", text)
                self.assert_measured(name, path, text, lines)

    def test_raw_string_interpolation_is_scanned_with_the_matching_hashes(self):
        text = "let s = #\"a \\(x) \\#(f { 1 }) b\"#\nlet t = ##\"\\#( { \"##\n"
        self.assertEqual([f["name"] for f in bracescan.scan(text, "swift")], ["f"])
        _, text, lines = UNIDENTIFIED["swift raw interpolation, two hashes"]
        self.assertGreaterEqual(max(f["lines"] for f in bracescan.scan(text, "swift")), lines)
        _, text, lines = SOL_F1["swift raw-string interpolation"]
        self.assertEqual([f["lines"] for f in bracescan.scan(text, "swift")], [lines])


JL = "    System.out.println(1);\n" * 198
SOL_R3 = {  # S-1, S-2: zero spans and no hard finding on e51c545 (return-free)
    "S-1 container word in a parameter list": ("src/A.java", "class object {}\nclass A {\n  void f(object value) {\n" +
                                               JL + "  }\n}\n", 200),
    "S-2 label in a namespace": ("src/a.ts", "namespace N {\n  work: {\n" + "    console.log(1);\n" * 198 + "  }\n}\n",
                                 200),
}


def forced(kind, marker):
    """_identify, except that a header containing marker is classified as kind (a deliberate misclassification)."""
    real = bracescan._identify

    def identify(header, lang, parent, *rest):
        return (kind, "f" if kind == "container" else None) if marker in header else real(header, lang, parent, *rest)
    return mock.patch.object(bracescan, "_identify", identify)


class ResidualAndNetTests(unittest.TestCase):
    """S-1..S-3 and reconciliation r4: language-appropriate rules, and the net that bounds
    whatever a skipped (container, type or control) block holds, whatever the classification."""

    def test_sol_round3_reproductions(self):
        for name, (path, text, lines) in SOL_R3.items():
            with self.subTest(shape=name):
                self.assertNotIn("return", text)
                UnidentifiedBlockTests.assert_measured(self, name, path, text, lines)

    def test_s3_new_method_under_a_baselined_ancestor_is_a_new_violation(self):
        before = "function outer() {\n" + "  console.log(1);\n" * 202 + "}\n"
        after = ("function outer() {\n  class C {\n    on() {\n" + "      console.log(1);\n" * 198 +
                 "    }\n  }\n}\n")
        baseline = {f["key"]: f["value"] for f in hard_findings("src/a.js", before)}
        self.assertEqual(baseline, {"fn:src/a.js::outer": 204})
        failures, _ = sizes.ratchet(sizes.scan_file("src/a.js", after.encode()), baseline)
        self.assertEqual(failures, ["new violation: fn:src/a.js::outer::C::on = 200 (limit 150)"])

    def test_t1_keyword_named_object_method_is_its_own_violation(self):
        method = lambda name: "  " + name + "() {\n" + "    step();\n" * 99 + "  },\n"
        before = "const iterator = {\n" + method("next") + method("close") + "};\n"
        phase = lambda n: "    if (ready%d) {\n" % n + "      step();\n" * 48 + "    }\n"
        after = "const iterator = {\n  return() {\n" + "".join(phase(n) for n in range(4)) + "  }\n};\n"
        baseline = {f["key"]: f["value"] for f in hard_findings("src/iterator.js", before)}
        self.assertEqual(baseline, {"fn:src/iterator.js::iterator": 204})
        failures, _ = sizes.ratchet(sizes.scan_file("src/iterator.js", after.encode()), baseline)
        self.assertEqual(failures, ["new violation: fn:src/iterator.js::return = 202 (limit 150)"])

    def test_js_keyword_methods_versus_statements(self):
        cases = [("js", "const p = {\n  then(f) {\n    g();\n  },\n  catch(f) {\n    g();\n  },\n  finally(f) {\n"
                        "    g();\n  }\n};\n", ["then", "catch", "finally", "p"]),
                 ("ts", "class It {\n  return(v?: number) {\n    g();\n  }\n  throw(e: Error) {\n    g();\n  }\n}\n",
                  ["It::return", "It::throw"]),
                 ("js", "function f() {\n  try {\n    g();\n  } catch (e) {\n    h();\n  } finally {\n    k();\n"
                        "  }\n}\n", ["f"])]
        for lang, text, names in cases:
            with self.subTest(lang=lang, names=names):
                self.assertEqual([f["qualname"] for f in named(bracescan.scan(text, lang))], names)

    def test_keywords_are_language_appropriate_and_outside_parentheses(self):
        cases = [("java", "class A {\n  void f(object o, record r) {\n    g();\n  }\n}\n", ["A::f"]),
                 ("java", "record R(int x) {\n  int m() {\n    return x;\n  }\n}\n", ["R::m"]),
                 ("kotlin", "object O {\n    fun m() {\n        g()\n    }\n}\n", ["O::m"]),
                 ("ts", "function f(x: { object: 1 }) {\n  g();\n}\n", ["x", "f"]),
                 ("js", "class C {\n  on() {\n    g();\n  }\n  select() {\n    g();\n  }\n}\n", ["C::on", "C::select"]),
                 ("dart", "void f() {\n  try {\n    g();\n  } on FormatException {\n    h();\n  }\n}\n", ["f"]),
                 ("dart", "mixin M on A {\n  void m() {\n    g();\n  }\n}\n", ["M::m"]),
                 ("kotlin", "fun f() {\n    select {\n        g()\n    }\n}\n", ["f::select", "f"]),
                 ("go", "package x\n\nfunc f() {\n\tselect {\n\t}\n}\n", ["f"])]
        for lang, text, names in cases:
            with self.subTest(lang=lang, names=names):
                self.assertEqual([f["qualname"] for f in named(bracescan.scan(text, lang))], names)

    def test_control_header_directly_in_a_class_body_is_hard_unmeasured(self):
        body = "    x();\n" * 198
        for path, text in (("src/a.ts", "class A {\n  if (x) {\n" + body + "  }\n}\n"),
                           ("src/A.java", "class A {\n  synchronized (x) {\n" + body + "  }\n}\n"),
                           ("lib/a.dart", "class A {\n  for (;;) {\n" + body + "  }\n}\n")):
            with self.subTest(path=path):
                self.assertEqual([f["key"] for f in hard_findings(path, text)], ["unmeasured:" + path])
        text = "namespace N {\n  if (x) {\n" + body + "  }\n}\n"
        found = hard_findings("src/a.ts", text)
        self.assertEqual([(f["key"], f["value"]) for f in found], [("fn:src/a.ts::N::<block>", 200)])

    def test_kotlin_and_swift_control_expressions_in_a_class_body_are_measured(self):
        kotlin = ("class A {\n    val x = if (c) {\n        1\n    } else {\n" + KT + "    }\n"
                  "    val t = try {\n        f()\n    } catch (e: Exception) {\n        0\n    }\n}\n")
        swift = "class A {\n    let x = if c {\n        1\n    } else {\n" + SW + "    }\n}\n"
        for path, text in (("src/A.kt", kotlin), ("S/a.swift", swift)):
            with self.subTest(path=path):
                found = hard_findings(path, text)
                self.assertEqual([(f["kind"], f["value"]) for f in found], [("function", 200)])
        self.assertEqual([f["key"] for f in hard_findings("src/A.kt", "class A {\n    while (x) {\n    }\n}\n")],
                         ["unmeasured:src/A.kt"])

    def test_net_bounds_a_misclassified_flat_body(self):
        method = "  void f() {\n" + JL + "  }\n"
        shapes = {"container": ("class A {\n" + method + "}\n", "A::f", "A::f::<body>"),
                  "type": ("class A {\n" + method + "}\n", "A::f", "A::<body>"),
                  "control": ("class A {\n  void g() {\n" + method + "  }\n}\n", "A::g::f", "A::g::<body>")}
        for kind, (text, fn, net) in shapes.items():
            with self.subTest(kind=kind):
                fn, net = "fn:src/A.java::" + fn, "fn:src/A.java::" + net
                self.assertIn(fn, [f["key"] for f in hard_findings("src/A.java", text)])
                with forced(kind, "void f()"):
                    found = {f["key"]: f for f in hard_findings("src/A.java", text)}
                self.assertNotIn(fn, found)
                self.assertEqual((found[net]["value"], found[net]["level"]), (200, "hard"))

    def test_net_counts_every_line_of_nested_skipped_blocks_once(self):
        text = ("class Outer {\n    val a = 1\n    fun m(): Int {\n        return a\n    }\n    fun e() =\n"
                "        a + 1\n    class Inner {\n        val c = 2\n        fun n() {\n            println(c)\n"
                "        }\n    }\n}\n")
        found = [(f["qualname"], f["lines"]) for f in bracescan.scan(text, "kotlin")]
        self.assertEqual(sorted(found), [("Outer::<body>", 3), ("Outer::Inner::<body>", 3), ("Outer::Inner::n", 3),
                                         ("Outer::e", 2), ("Outer::m", 3)])
        self.assertEqual(sum(n for _, n in found), text.count("\n"))


class RecordGlobTests(unittest.TestCase):
    def test_task_rule_covers_direct_children_only(self):
        self.assertTrue(sizes.path_glob("project/tasks/m8-019-x.md", "project/tasks/*.md"))
        self.assertFalse(sizes.path_glob("project/tasks/archive/m2-002-x.md", "project/tasks/*.md"))

    def test_baseline_has_no_archived_task_entries(self):
        self.assertFalse([k for k in sizes.load_baseline() if "project/tasks/archive/" in k])


class ReviewCoverageTests(unittest.TestCase):
    def test_current_tools_and_authority_paths_need_cross_family_review(self):
        patterns = reviews.load_patterns()
        paths = [
            "scripts/lib/rustfmt.py", "scripts/lib/secrets.py", "scripts/lib/reviews.py",
            "scripts/lib/longev.py", "gates/tiers.toml", "gates/secret-fixtures.toml",
            "project/handoffs/m8-023-bundle6b-endpoint-local-operations-contract-2026-08-29.md",
            "project/tasks/m8-019-account-epoch-encryption-contract.md",
            "docs/m8-account-authority-grant-foundation-contract.md", "docs/validation/README.md",
            "core/wire/src/lib.rs", ".gitignore", "sample/.gitignore",
            "core/crypto/src/lib.rs", "spec/v2.md", "test-vectors/v1/a.bin", "gates/lifecycle.toml",
        ]
        hits = reviews.sensitive(paths, patterns)
        self.assertEqual(sorted(hits), sorted(paths))
        ordinary = ["README.md", "project/board.md", "tools/ordinary-helper.py"]
        self.assertEqual(reviews.sensitive(ordinary, patterns), {})

    def test_vendored_ml_dsa_sources_and_evidence_need_cross_family_review(self):
        paths = helpers.git(helpers.REPO, "ls-files", "core/third_party/").splitlines()
        self.assertTrue(paths)
        self.assertTrue(any(p.endswith("/source/src/signing.rs") for p in paths))
        self.assertTrue(any(p.endswith(".patch") for p in paths))
        self.assertEqual(set(reviews.sensitive(paths, reviews.load_patterns())), set(paths))


if __name__ == "__main__":
    unittest.main()
