"""Fast unit tests: TOML subset, Rust scanner, ratchet, known failures, reviews, parsers."""

import datetime
import unittest

import helpers  # noqa: F401  (puts scripts/ on sys.path)
import sys

from lib import cargotargets, common, knownfail, pubspec, reviews, rustscan, sizes, testsrun, tomlmini

RUST = r'''
//! file doc with { brace
use std::fmt;

pub fn short(x: [u8; 32]) -> u8 {
    let s = "}{ not code";
    let r = r#"raw } string"#;
    let c = '}';
    let l: &'static str = "x";
    x[0]
}

#[cfg(test)]
fn test_only_helper() {}

pub fn reads_cfg() -> bool {
    cfg!(test)
}

impl fmt::Display for Thing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        /* nested /* comment } */ still comment */
        write!(f, "thing")
    }
}

#[cfg(test)]
mod tests {
    #[cfg(test)]
    fn inside_tests_is_fine() {}

    #[test]
    fn checks_short() {
        assert_eq!(super::short([1; 32]), 1);
    }
}
'''


class TomlSubsetTests(unittest.TestCase):
    def test_parses_tables_arrays_and_dates(self):
        data = tomlmini.loads('# c\n[a]\nx = 1\ny = "s # not comment"\nz = [\n "p",\n "q",\n]\n'
                              '[[t]]\nd = 2026-12-08\nf = 0.5\n[[t]]\nb = true\n')
        self.assertEqual(data["a"], {"x": 1, "y": "s # not comment", "z": ["p", "q"]})
        self.assertEqual(data["t"], [{"d": "2026-12-08", "f": 0.5}, {"b": True}])

    def test_rejects_unsupported_syntax(self):
        for text in ('x = { a = 1 }\n', 'x = 1\nx = 2\n', 'x = 12:00\n', '[a\n'):
            with self.assertRaises(tomlmini.TomlError):
                tomlmini.loads(text)

    def test_loads_repository_manifests(self):
        for name in ("tiers.toml", "dependencies.toml", "records.toml", "known-failures.toml", "size-exempt.toml",
                     "lifecycle.toml", "path-policy.toml", "secret-fixtures.toml"):
            tomlmini.load(helpers.REPO + "/gates/" + name)
        tomlmini.load(helpers.REPO + "/deny.toml")


class RustScanTests(unittest.TestCase):
    def setUp(self):
        self.scan = rustscan.scan(RUST)

    def fn(self, name):
        return [f for f in self.scan.functions if f["name"] == name][0]

    def test_function_spans_ignore_literals_and_comments(self):
        self.assertEqual(self.fn("short")["lines"], 7)
        self.assertEqual(self.fn("fmt")["lines"], 4)
        self.assertEqual(self.fn("fmt")["qualname"], "impl fmt::Display for Thing::fn fmt")

    def test_test_module_and_test_functions(self):
        self.assertEqual([m["name"] for m in self.scan.test_modules], ["tests"])
        self.assertTrue(self.fn("checks_short")["test"])
        self.assertFalse(self.fn("short")["test"])

    def test_cfg_test_outside_test_module_is_flagged(self):
        kinds = sorted(v["kind"] for v in self.scan.cfg_violations)
        self.assertEqual(kinds, ["cfg!(test)", "cfg(test) outside a test module"])

    def test_test_files_are_not_flagged(self):
        self.assertEqual(rustscan.scan(RUST, test_file=True).cfg_violations, [])


def finding(key, value, level="hard"):
    return {"key": key, "value": value, "level": level, "kind": "function", "path": "p", "limit": 150,
            "test": False}


class RatchetTests(unittest.TestCase):
    def test_new_grown_and_stale_entries_fail(self):
        base = {"fn:a::f": 200, "fn:a::g": 300, "fn:a::gone": 400}
        failures, notes = sizes.ratchet([finding("fn:a::f", 201), finding("fn:a::g", 250),
                                         finding("fn:a::new", 160)], base)
        text = "\n".join(failures)
        self.assertIn("baseline entry grew: fn:a::f 200 -> 201", text)
        self.assertIn("new violation: fn:a::new", text)
        self.assertIn("not removed from baseline: fn:a::gone", text)
        self.assertNotIn("fn:a::g ", text)
        self.assertEqual(len(notes), 1)

    def test_equal_baseline_passes_and_soft_findings_are_not_ratcheted(self):
        failures, _ = sizes.ratchet([finding("fn:a::f", 200), finding("fn:a::s", 90, "soft")], {"fn:a::f": 200})
        self.assertEqual(failures, [])

    def test_tighten_never_adds_or_raises(self):
        base = {"k1": 200, "k2": 300, "k3": 400}
        out = sizes.tightened(base, [finding("k1", 250), finding("k2", 280), finding("k4", 999)])
        self.assertEqual(out, {"k1": 200, "k2": 280})

    def test_limits_and_classification(self):
        self.assertTrue(sizes.is_test_path("crates/core/tests/a.rs"))
        self.assertTrue(sizes.is_test_path("src/foo/tests.rs"))
        self.assertFalse(sizes.is_test_path("src/attestation.rs"))
        body = "fn big() {\n" + "    let x = 1;\n" * 160 + "}\n"
        keys = {f["key"]: f["level"] for f in sizes.scan_file("src/a.rs", body.encode())}
        self.assertEqual(keys["fn:src/a.rs::fn big"], "hard")
        self.assertEqual(sizes.language("scripts/check", b"#!/usr/bin/env python3\n"), "python")


    def test_source_roles_follow_cargo_targets_and_production_module_reach(self):
        contents = {
            "crate/Cargo.toml": b'[package]\nname = "demo"\n[[test]]\npath = "fixtures/scenarios.rs"\n',
            "crate/src/lib.rs": b'#[path = "../tests/shipped.rs"]\nmod shipped;\n',
            "crate/tests/shipped.rs": b'',
            "crate/tests/public_contract.rs": b'mod support;\n',
            "crate/tests/support/mod.rs": b'',
            "crate/fixtures/scenarios.rs": b'',
            "crate/src/unrelated_tests.rs": b'',
        }

        class Source:
            def read_many(self, paths):
                return ((p, contents[p]) for p in paths)

        found = cargotargets.test_sources(Source(), contents)
        self.assertEqual(found, {"crate/tests/public_contract.rs", "crate/tests/support/mod.rs",
                                 "crate/fixtures/scenarios.rs"})

    def test_cr_and_crlf_match_lf_for_file_and_function_spans(self):
        body = b"def action():\n" + b"    pass\n" * 160 + b"# tail\n" * 700 + b"# no terminator"
        found = sizes.scan_file("src/worker.py", body)
        self.assertEqual({row["kind"]: row["value"] for row in found}, {"file": 862, "function": 161})
        for newline in (b"\r", b"\r\n"):
            self.assertEqual(sizes.scan_file("src/worker.py", body.replace(b"\n", newline)), found)


class KnownFailureTests(unittest.TestCase):
    today = datetime.date(2026, 11, 8)

    def entry(self, test="t1", expires="2026-12-01", impact="no-guarantee-impact"):
        return {"test": test, "reason": "r", "impact": impact, "expires": expires}

    def test_expiry_rules(self):
        self.assertEqual(knownfail.validate([self.entry()], self.today), [])
        self.assertIn("expired", knownfail.validate([self.entry(expires="2026-11-07")], self.today)[0])
        self.assertIn("more than 30 days", knownfail.validate([self.entry(expires="2026-12-09")], self.today)[0])
        self.assertEqual(knownfail.validate([self.entry(expires="2026-12-08")], self.today), [])

    def test_guarantee_weakening_needs_owner_acceptance(self):
        problems = knownfail.validate([self.entry(impact="guarantee-weakened")], self.today)
        self.assertIn("owner_risk_acceptance", problems[0])

    def test_evaluation(self):
        entries = [self.entry("a"), self.entry("b"), self.entry("c")]
        failures, quarantined, not_run = knownfail.evaluate(entries, {"a": "failed", "b": "ok", "d": "failed",
                                                                      "e": "ok"})
        self.assertEqual(quarantined, ["a"])
        self.assertEqual(not_run, ["c"])
        self.assertEqual(sorted(failures), ["listed known failure now passes (remove the entry): b",
                                            "unlisted failure: d"])

    def test_repository_entries_are_valid_today(self):
        from lib import lifecycle, sources
        allowed = lifecycle.unknown_allowed(lifecycle.load(sources.Source("tree")))
        self.assertEqual(knownfail.validate(knownfail.load(), unknown_allowed=allowed), [])

    def test_unknown_impact_only_for_pinned_transition_debt(self):
        unknown = self.entry("frozen", impact="unknown")
        self.assertEqual(knownfail.validate([unknown], self.today, unknown_allowed={"frozen"}), [])
        problems = knownfail.validate([self.entry("new", impact="unknown")], self.today, unknown_allowed={"frozen"})
        self.assertIn("impact unknown is allowed only for the pinned transition debt", problems[0])


CAND, BASE = "a" * 40, "b" * 40


def note(**over):
    fields = {"candidate": CAND, "base": BASE, "reviewer": "r", "reviewer_family": "gpt",
              "author_family": "claude", "verdict": "approve", "findings": "closed"}
    fields.update(over)
    return "\n".join("%s: %s" % kv for kv in fields.items()) + "\n\nfree text\n"


class ReviewTests(unittest.TestCase):
    patterns = reviews.load_patterns(text="scripts/\n*Cargo.lock\ndocs/invariants.md\n# c\n")

    def test_pattern_kinds(self):
        hits = reviews.sensitive(["scripts/check", "a/b/Cargo.lock", "docs/invariants.md", "docs/x.md"],
                                 self.patterns)
        self.assertEqual(sorted(hits), ["a/b/Cargo.lock", "docs/invariants.md", "scripts/check"])

    def test_actual_sensitive_gate_and_integrity_paths(self):
        paths = ["app/flutter/android/gradle/verification-metadata.xml", "tools/u10-session/exposure.py",
                 "core/vendor.config.toml", "client/native/vendor.config.toml", ".gitleaksignore",
                 "a/b/.gitleaksignore"]
        self.assertEqual(set(reviews.sensitive(paths, reviews.load_patterns())), set(paths))

    def test_sensitive_change_needs_cross_family_note(self):
        same = note(reviewer_family="claude")
        problems, _ = reviews.verify([("n", same)], CAND, BASE, ["scripts/check"], self.patterns, [])
        self.assertTrue(any("another model family" in p for p in problems))
        problems, _ = reviews.verify([], CAND, BASE, ["scripts/check"], self.patterns, [])
        self.assertTrue(any("no approving review note" in p for p in problems))
        problems, _ = reviews.verify([("n", note())], CAND, BASE, ["scripts/check"], self.patterns, [])
        self.assertEqual(problems, [])

    def test_note_for_earlier_commit_or_open_findings_is_rejected(self):
        problems, _ = reviews.verify([("n", note(candidate="c" * 40))], CAND, BASE, ["x"], self.patterns, [])
        self.assertTrue(any("delta review" in p for p in problems))
        problems, _ = reviews.verify([("n", note(findings="open"))], CAND, BASE, ["x"], self.patterns, [])
        self.assertTrue(any("still open" in p for p in problems))

    def test_protected_range_records_independent_coverage_for_both_author_families(self):
        notes = [("claude-work", note()), ("gpt-work", note(author_family="gpt", reviewer_family="claude"))]
        problems, summary = reviews.verify(notes, CAND, BASE, ["scripts/check"], self.patterns, [])
        self.assertEqual(problems, [])
        self.assertEqual(summary["protected_author_families"], ["claude", "gpt"])
        self.assertEqual(summary["protected_authorship_basis"], "approving-note declarations")
        self.assertEqual(summary["cross_family_notes"], ["claude-work", "gpt-work"])

    def test_rejects_malformed_soft_limit_header_even_without_a_crossing(self):
        text = note().replace("\n\n", "\nsoft_limit: src/a.rs: no item\n\n")
        problems, _ = reviews.verify([("n", text)], CAND, BASE, [], self.patterns, [])
        self.assertTrue(any("soft-limit" in problem for problem in problems))

    def test_soft_limit_needs_reason(self):
        args = (CAND, BASE, ["src/a.rs"], self.patterns, ["fn:src/a.rs::fn big"])
        problems, _ = reviews.verify([("n", note())], *args)
        self.assertTrue(any("soft-limit" in p for p in problems))
        with_reason = note().replace("\n\n", "\nsoft_limit: src/a.rs fn big: one match arm per message kind\n\n")
        self.assertEqual(reviews.verify([("n", with_reason)], *args)[0], [])

        for line in ("src/a.rs", "src/a.rs fn other: unrelated", "src/a.rs fn big:   ",
                     "src/other.rs fn big: mentions src/a.rs", "other/src/a.rs fn big: different file"):
            with self.subTest(line=line):
                text = note().replace("\n\n", "\nsoft_limit: " + line + "\n\n")
                self.assertTrue(any("soft-limit" in problem for problem in reviews.verify([("n", text)], *args)[0]))
        qualified = note().replace("\n\n", "\nsoft_limit: src/a.rs m::f: coverage: all variants\n\n")
        self.assertEqual(reviews.verify([("n", qualified)], *args[:-1], ["fn:src/a.rs::m::f"])[0], [])
        file_reason = note().replace("\n\n", "\nsoft_limit: src/a.rs file: retain the small related helpers\n\n")
        self.assertEqual(reviews.verify([("n", file_reason)], *args[:-1], ["file:src/a.rs"])[0], [])

    def test_soft_limit_subject_can_contain_colon_space(self):
        subject = "src/a.rs impl<F: Fs, T: Copy>::fn transact"
        args = (CAND, BASE, ["src/a.rs"], self.patterns, ["fn:src/a.rs::impl<F: Fs, T: Copy>::fn transact"])
        text = note().replace("\n\n", "\nsoft_limit: " + subject + ": coverage: each transaction state\n\n")
        self.assertEqual(reviews.verify([("n", text)], *args)[0], [])
        for bad in (subject + ":   ", subject + "_other: wrong method", "src/a.rs impl<F: wrong subject"):
            with self.subTest(entry=bad):
                text = note().replace("\n\n", "\nsoft_limit: " + bad + "\n\n")
                problems, _ = reviews.verify([("n", text)], *args)
                self.assertTrue(any("crossing without a reason" in p for p in problems), problems)


class ParserTests(unittest.TestCase):
    def test_libtest_output(self):
        text = ("     Running unittests src/lib.rs (target/debug/deps/core_lib-0123456789abcdef)\n"
                "running 3 tests\ntest a::tests::x ... ok\ntest a::tests::y ... FAILED\ntest a::tests::z ... ignored\n"
                "test result: FAILED. 1 passed; 1 failed; 1 ignored; 0 measured; 0 filtered out\n"
                "     Running tests/it.rs (target/debug/deps/it-0123456789abcdef)\nrunning 1 test\ntest w ... ok\n")
        results, counts, problems = testsrun.parse_libtest(text + "test result: ok. 1 passed; 0 failed; 0 ignored\n")
        self.assertEqual(results, {"core_lib::a::tests::x": "ok", "core_lib::a::tests::y": "failed",
                                   "core_lib::a::tests::z": "ignored", "it::w": "ok"})
        self.assertEqual(counts["failed"], 1)
        self.assertEqual(problems, [])

    def test_merged_streams_keep_their_order(self):
        script = "import sys\nfor i in range(3):\n sys.stderr.write('e%d\\n' % i); sys.stderr.flush()\n" \
                 " sys.stdout.write('o%d\\n' % i); sys.stdout.flush()\n"
        code, out, _, _ = common.run([sys.executable, "-c", script], merge_stderr=True)
        self.assertEqual(out.decode().split(), ["e0", "o0", "e1", "o1", "e2", "o2"])

    def test_unittest_output_both_formats(self):
        detail = "=" * 70 + "\nFAIL: test_b (test_x.T.test_b)\n" + "-" * 70 + \
                 "\nTraceback (most recent call last):\nAssertionError: public fixture\n\n"
        text = "test_a (test_x.T) ... ok\ntest_b (test_x.T.test_b) ... FAIL\ntest_c (test_x.T) ... skipped 'n'\n" \
               "test_d (test_x.T)\nA docstring line ... ok\n" \
               "test_e (test_x.T) ... /x/test_x.py:3: ResourceWarning: unclosed file\n  f = open(p)\nok\n\n" \
               + detail + "-" * 70 + "\nRan 5 tests in 0.1s\n\nFAILED (failures=1, skipped=1)\n"
        results, counts, problems = testsrun.parse_unittest(text, "m")
        self.assertEqual(results, {"m::test_x.T.test_a": "ok", "m::test_x.T.test_b": "failed",
                                   "m::test_x.T.test_c": "ignored", "m::test_x.T.test_d": "ok",
                                   "m::test_x.T.test_e": "ok"})
        self.assertEqual(problems, [])
        self.assertEqual(testsrun.parse_unittest(text.replace(detail, ""), "m")[2],
                         ["unittest failure detail count differs from the footer"])
        self.assertIn("ran 6 tests", testsrun.parse_unittest(text.replace("Ran 5", "Ran 6"), "m")[2][0])

    def test_pub_constraints(self):
        self.assertTrue(pubspec.satisfies("2.7.1", "^2.7.0"))
        self.assertFalse(pubspec.satisfies("3.0.0", "^2.7.0"))
        self.assertFalse(pubspec.satisfies("0.3.0", "^0.2.1"))
        self.assertTrue(pubspec.satisfies("1.5.0", ">=1.0.0 <2.0.0"))
        self.assertFalse(pubspec.satisfies("1.2.3", "1.2.4"))

    def test_tier_selection(self):
        items = [{"id": "f", "tier": "fast"}, {"id": "fc", "tier": "fast", "covered_in_full": True},
                 {"id": "u", "tier": "full"}, {"id": "l", "tier": "long"}]
        ids = lambda tier: [i["id"] for i in testsrun.items_for(tier, items)]  # noqa: E731
        self.assertEqual(ids("fast"), ["f", "fc"])
        self.assertEqual(ids("full"), ["f", "u"])
        self.assertEqual(ids("long"), ["l"])


if __name__ == "__main__":
    unittest.main()
