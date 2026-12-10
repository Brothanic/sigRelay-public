"""G-6 / G-7: complete test identities, reconciliation, explained exits, Long debt."""

import heapq
import json
import os
from pathlib import Path
import tempfile
from types import SimpleNamespace
import unittest
from unittest import mock

import helpers  # noqa: F401  (puts scripts/ on sys.path)
from lib import common, devmerge, evbundle, knownfail, longev, mergeflow, testcheck, testsrun

DOCTESTS = ("   Doc-tests demo\n\nrunning 2 tests\n"
            "test src/lib.rs - foo (line 1) ... FAILED\n"
            "test src/lib.rs - bar (line 9) ... ok\n\nfailures:\n\n---- src/lib.rs - foo (line 1) stdout ----\n"
            "error: test failed\ntest fake ... ok\n\nfailures:\n    src/lib.rs - foo (line 1)\n\n"
            "test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out\n\n"
            "error: doctest failed, to rerun pass `--doc`\n")
SUITE = ("     Running unittests src/lib.rs (target/debug/deps/demo-0123456789abcdef)\n\nrunning 2 tests\n"
         "test a::ok_case ... ok\ntest a::known ... FAILED\n\nfailures:\n\nfailures:\n    a::known\n\n"
         "test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out\n\n"
         "error: test failed, to rerun pass `--lib`\n")
INTERRUPTED_FAILURE = "test a::known ... recovery binding refused: capture segment missing\nFAILED\n"


class LibtestParseTests(unittest.TestCase):
    def test_displayed_output_with_another_complete_cargo_transcript_is_refused(self):
        """A printed suite header opens a suite. A test that shows a whole Cargo transcript has to indent it."""
        text = ("     Running unittests src/lib.rs (target/debug/deps/outer-0123456789abcdef)\n\n"
                "running 1 test\ntest prints_transcript ... ok\n\nsuccesses:\n\n"
                "---- prints_transcript stdout ----\n"
                "     Running unittests src/lib.rs (target/debug/deps/child-0123456789abcdef)\n\n"
                "running 1 test\ntest child_example ... ok\n"
                "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n"
                "\nsuccesses:\n    prints_transcript\n\n"
                "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n")
        results, _, problems = testsrun.parse_libtest(text)
        self.assertEqual(results, {"outer::prints_transcript": "ok", "child::child_example": "ok"})
        self.assertEqual(problems, ["suite child has a duplicate result summary",
                                    "suite outer ended without a result summary (crash or abort)"])

    def test_adjacent_split_failure_has_the_same_identity_and_counts(self):
        text = SUITE.replace("test a::known ... FAILED\n", INTERRUPTED_FAILURE)
        expected = ({"demo::a::ok_case": "ok", "demo::a::known": "failed"},
                    {"passed": 1, "failed": 1, "ignored": 0}, [])
        self.assertEqual(testsrun.parse_libtest(text), expected)

    def test_split_failure_needs_an_adjacent_verdict(self):
        for footer in ("", "\nFAILED\n", "ok\n"):
            with self.subTest(footer=footer):
                text = SUITE.replace("test a::known ... FAILED\n", INTERRUPTED_FAILURE.splitlines()[0] +
                                     "\n" + footer)
                results, _, problems = testsrun.parse_libtest(text)
                self.assertNotIn("demo::a::known", results)
                self.assertTrue(any("do not match its summary" in p for p in problems))

    def test_split_failure_inside_captured_output_is_ignored(self):
        text = SUITE.replace("failures:\n", "failures:\n" + INTERRUPTED_FAILURE, 1)
        self.assertEqual(testsrun.parse_libtest(text), testsrun.parse_libtest(SUITE))

    def test_two_doctests_in_one_file_keep_distinct_identities(self):
        results, counts, problems = testsrun.parse_libtest(DOCTESTS.replace("error: doctest failed, to rerun "
                                                                            "pass `--doc`\n", ""))
        self.assertEqual(results, {"demo-doc::src/lib.rs - foo (line 1)": "failed",
                                   "demo-doc::src/lib.rs - bar (line 9)": "ok"})
        self.assertEqual(problems, [])

    def test_summary_mismatch_is_a_problem(self):
        text = SUITE.replace("test a::known ... FAILED\n", "")
        _, _, problems = testsrun.parse_libtest(text)
        self.assertTrue(any("do not match its summary" in p for p in problems), problems)

    def test_duplicate_identity_is_a_problem(self):
        text = SUITE.replace("test a::known ... FAILED\n", "test a::ok_case ... FAILED\n")
        _, _, problems = testsrun.parse_libtest(text)
        self.assertTrue(any("duplicate test identity" in p for p in problems), problems)

    def test_build_error_and_crash_are_problems(self):
        _, _, problems = testsrun.parse_libtest(SUITE + "error[E0425]: cannot find value `x`\n")
        self.assertIn("cargo reported a build or harness error", problems)
        crashed = SUITE.split("\nfailures:")[0]  # suite aborted before its summary
        _, _, problems = testsrun.parse_libtest(crashed)
        self.assertTrue(any("without a result summary" in p for p in problems), problems)

    def test_expected_rerun_hint_is_not_a_build_error(self):
        _, _, problems = testsrun.parse_libtest(SUITE)
        self.assertEqual(problems, [])


HEADER = "     Running unittests src/lib.rs (target/debug/deps/demo-0123456789abcdef)\n\n"
PASS_BODY = "running 2 tests\ntest a::x ... ok\ntest a::y ... ok\n\n"
PASS_SUMMARY = "test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n"
PASSING = HEADER + PASS_BODY + PASS_SUMMARY
FAIL_OPEN = ("running 2 tests\ntest a::x ... ok\ntest a::y ... FAILED\n\nfailures:\n\n---- a::y stdout ----\n"
             "public fixture output\n")
FAIL_SUMMARY = "test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n"
FAIL_CLOSE = "\nfailures:\n    a::y\n\n" + FAIL_SUMMARY
FAILING = HEADER + FAIL_OPEN + FAIL_CLOSE
PASS_RESULTS = {"demo::a::x": "ok", "demo::a::y": "ok"}
FAIL_RESULTS = {"demo::a::x": "ok", "demo::a::y": "failed"}
CARGO_ITEM = {"id": "core", "kind": "cargo", "timeout": 10}


def parsed_record(text, exit_code):
    results, counts, problems = testsrun.parse_libtest(text)
    return dict(run_record(results, exit_code, problems), counts=counts)


class LibtestVerdictTests(unittest.TestCase):
    """GATES-FIX-1 DR-14 (catalog G01): the suite verdict has to agree with its counters and named outcomes."""

    CONTRADICTION = "suite demo: verdict contradicts the summary counts"

    def test_coherent_passing_and_failing_suites_keep_their_own_results(self):
        self.assertEqual(testsrun.parse_libtest(PASSING), (PASS_RESULTS, {"passed": 2, "failed": 0, "ignored": 0}, []))
        self.assertEqual(testsrun.parse_libtest(FAILING), (FAIL_RESULTS, {"passed": 1, "failed": 1, "ignored": 0}, []))
        self.assertEqual(testcheck.item_problems(CARGO_ITEM, parsed_record(PASSING, 0), set()), [])
        self.assertEqual(testcheck.item_problems(CARGO_ITEM, parsed_record(FAILING, 101), {"demo::a::y"}), [])
        self.assertEqual(testcheck.item_problems(CARGO_ITEM, parsed_record(FAILING, 101), set()),
                         ["core: exit 101 not fully explained by valid known failures"])

    def test_failed_verdict_with_zero_failures_is_refused(self):
        text = PASSING.replace("test result: ok.", "test result: FAILED.")
        results, counts, problems = testsrun.parse_libtest(text)
        self.assertEqual((results, counts), testsrun.parse_libtest(PASSING)[:2])  # only the verdict differs
        self.assertEqual(problems, [self.CONTRADICTION])
        self.assertEqual(testcheck.item_problems(CARGO_ITEM, parsed_record(text, 0), set()),
                         ["core: " + self.CONTRADICTION])
        self.assertEqual(testcheck.item_problems(CARGO_ITEM, parsed_record(text, 101), set()),
                         ["core: " + self.CONTRADICTION, "core: command failed (exit 101) without a failing test"])

    def test_ok_verdict_with_a_failure_is_refused(self):
        text = FAILING.replace("test result: FAILED.", "test result: ok.")
        results, counts, problems = testsrun.parse_libtest(text)
        self.assertEqual((results, counts), testsrun.parse_libtest(FAILING)[:2])
        self.assertEqual(problems, [self.CONTRADICTION])
        # Not even a valid known failure explains it.
        self.assertEqual(testcheck.item_problems(CARGO_ITEM, parsed_record(text, 101), {"demo::a::y"}),
                         ["core: " + self.CONTRADICTION, "core: exit 101 not fully explained by valid known failures"])
        self.assertEqual(testcheck.item_problems(CARGO_ITEM, parsed_record(text, 0), {"demo::a::y"}),
                         ["core: " + self.CONTRADICTION, "core: exit 0 but 1 failed test(s) parsed"])

    def test_unknown_verdict_words_are_refused(self):
        for word in ("OK", "failed", "FAIL", "passed", "ignored"):
            with self.subTest(verdict=word):
                text = PASSING.replace("test result: ok.", "test result: %s." % word)
                self.assertEqual(testsrun.parse_libtest(text)[2], [self.CONTRADICTION])

    def test_a_contradicting_suite_is_named_beside_a_coherent_one(self):
        other = PASSING.replace("deps/demo-", "deps/other-").replace("test result: ok.", "test result: FAILED.")
        for text in (PASSING + other, other + PASSING):
            self.assertEqual(testsrun.parse_libtest(text)[2], ["suite other: verdict contradicts the summary counts"])


class LibtestBoundaryTests(unittest.TestCase):
    """GATES-FIX-1 DR-14 (catalog G02): one announcement and one summary, each inside its suite."""

    DUPLICATE = "suite demo has a duplicate result summary"

    def test_missing_announcement_is_refused(self):
        for label, text in (("passing", PASSING), ("failing", FAILING)):
            with self.subTest(suite=label):
                self.assertEqual(testsrun.parse_libtest(text)[2], [])
                self.assertEqual(testsrun.parse_libtest(text.replace("running 2 tests\n", ""))[2],
                                 ["suite demo has no test-count announcement"])

    def test_announcement_shaped_text_does_not_replace_the_announcement(self):
        for line in ("running 2 tests now", " running 2 tests", "Running 2 tests", "running two tests",
                     "running -2 tests", "running 2 tests."):
            with self.subTest(line=line):
                text = PASSING.replace("running 2 tests\n", line + "\n")
                self.assertEqual(testsrun.parse_libtest(text)[2], ["suite demo has no test-count announcement"])
        captured = FAILING.replace("running 2 tests\n", "").replace("public fixture output\n", "running 2 tests\n")
        self.assertEqual(testsrun.parse_libtest(captured)[2], ["suite demo has no test-count announcement"])

    def test_duplicate_announcement_is_refused(self):
        for label, duplicate in (("identical", "running 2 tests\n"), ("conflicting", "running 3 tests\n"),
                                 ("zero", "running 0 tests\n")):
            for place, marker in (("adjacent", "test a::x"), ("interleaved", "test a::y")):
                with self.subTest(count=label, place=place):
                    text = PASSING.replace(marker, duplicate + marker)
                    results, _, problems = testsrun.parse_libtest(text)
                    self.assertEqual(results, PASS_RESULTS)
                    self.assertEqual(problems, ["suite demo has a duplicate test-count announcement"])

    def test_announcement_in_captured_output_is_not_a_duplicate(self):
        for line in ("running 2 tests\n", "running 9 tests\n"):
            text = FAILING.replace("public fixture output\n", line)
            self.assertEqual(testsrun.parse_libtest(text), testsrun.parse_libtest(FAILING))

    def test_announced_count_has_to_match_the_summary(self):
        for count in (0, 1, 3):
            with self.subTest(count=count):
                text = PASSING.replace("running 2 tests", "running %d tests" % count)
                self.assertEqual(testsrun.parse_libtest(text)[2],
                                 ["suite demo: announced %d tests, summary accounts for 2" % count])

    def test_repeated_terminal_summaries_are_refused(self):
        conflicting = PASS_SUMMARY.replace("2 passed", "3 passed")
        for label, extra in (("identical", PASS_SUMMARY), ("conflicting counters", conflicting),
                             ("conflicting verdict", PASS_SUMMARY.replace("ok.", "FAILED.")),
                             ("after a blank line", "\n" + PASS_SUMMARY)):
            with self.subTest(repeat=label):
                self.assertEqual(testsrun.parse_libtest(PASSING + extra), (
                    PASS_RESULTS, {"passed": 2, "failed": 0, "ignored": 0}, [self.DUPLICATE]))
        first = testsrun.parse_libtest(HEADER + PASS_BODY + conflicting + PASS_SUMMARY)[2]
        self.assertIn(self.DUPLICATE, first)  # a correct second summary cannot repair a wrong first one
        self.assertTrue(any("do not match its summary" in p for p in first), first)

    def test_two_suites_with_their_own_summaries_are_accepted(self):
        second = FAILING.replace("deps/demo-", "deps/other-")
        results, counts, problems = testsrun.parse_libtest(PASSING + "\n" + second)
        self.assertEqual(results, dict(PASS_RESULTS, **{"other::a::x": "ok", "other::a::y": "failed"}))
        self.assertEqual((counts, problems), ({"passed": 3, "failed": 1, "ignored": 0}, []))

    def test_a_duplicate_does_not_move_to_the_following_suite(self):
        second = PASSING.replace("deps/demo-", "deps/other-")
        self.assertEqual(testsrun.parse_libtest(PASSING + PASS_SUMMARY + second)[2], [self.DUPLICATE])

    def test_summary_outside_any_suite_is_refused(self):
        orphan = "libtest result summary without a suite header"
        for label, summary in (("ok", PASS_SUMMARY), ("failed", FAIL_SUMMARY),
                               ("zero", PASS_SUMMARY.replace("2 passed", "0 passed"))):
            with self.subTest(summary=label):
                self.assertEqual(testsrun.parse_libtest(summary + PASSING),
                                 (PASS_RESULTS, {"passed": 2, "failed": 0, "ignored": 0}, [orphan]))
        # A whole suite whose header is gone yields no results, and says why.
        self.assertEqual(testsrun.parse_libtest(PASS_BODY + PASS_SUMMARY),
                         ({}, {"passed": 0, "failed": 0, "ignored": 0}, [orphan]))

    def test_summary_without_its_suites_outcomes_is_refused(self):
        found = testsrun.parse_libtest(HEADER + "running 2 tests\n\n" + PASS_SUMMARY)
        self.assertEqual(found[0], {})
        self.assertEqual(found[2], ["suite demo: parsed results {'passed': 0, 'failed': 0, 'ignored': 0} do not match "
                                    "its summary {'passed': 2, 'failed': 0, 'ignored': 0}"])

    def test_header_without_a_summary_is_refused_before_another_suite(self):
        second = PASSING.replace("deps/demo-", "deps/other-")
        self.assertEqual(testsrun.parse_libtest(HEADER + PASS_BODY + second)[2],
                         ["suite demo ended without a result summary (crash or abort)"])


class LibtestCapturedOutputTests(unittest.TestCase):
    """GATES-FIX-1 DR-14 (catalog G02): test output that looks like libtest's own lines."""

    def test_captured_terminal_summary_is_refused_and_adds_no_result(self):
        for label, line in (("same counters", FAIL_SUMMARY), ("other counters", FAIL_SUMMARY.replace("1 passed", "9 passed")),
                            ("passing", PASS_SUMMARY)):
            with self.subTest(captured=label):
                results, counts, problems = testsrun.parse_libtest(FAILING.replace("public fixture output\n", line))
                self.assertEqual(results, FAIL_RESULTS)
                self.assertEqual(counts, {"passed": 1, "failed": 1, "ignored": 0})
                self.assertIn("suite demo has a duplicate result summary", problems)
                # A known failure does not make the ambiguous run acceptable.
                record = dict(run_record(results, 101, problems), counts=counts)
                self.assertIn("core: exit 101 not fully explained by valid known failures",
                              testcheck.item_problems(CARGO_ITEM, record, {"demo::a::y"}))

    def test_captured_text_that_only_mentions_a_summary_is_ignored(self):
        for line in (" " + FAIL_SUMMARY, "child: " + FAIL_SUMMARY, "test result: pending\n", "test result: ok\n",
                     "test result: ok. two passed; 0 failed; 0 ignored\n", "Test result: ok. 2 passed; 0 failed; 0 ignored\n"):
            with self.subTest(line=line):
                self.assertEqual(testsrun.parse_libtest(FAILING.replace("public fixture output\n", line)),
                                 testsrun.parse_libtest(FAILING))

    def test_captured_outcomes_never_become_results(self):
        captured = "test a::x ... FAILED\ntest a::z ... ok\ntest b::w ... ignored\n"
        self.assertEqual(testsrun.parse_libtest(FAILING.replace("public fixture output\n", captured)),
                         testsrun.parse_libtest(FAILING))

    def test_captured_suite_header_cannot_open_a_valid_suite(self):
        nested = PASSING.replace("deps/demo-", "deps/fake-")
        _, _, problems = testsrun.parse_libtest(FAILING.replace("public fixture output\n", nested))
        self.assertIn("suite demo ended without a result summary (crash or abort)", problems)
        self.assertIn("suite fake has a duplicate result summary", problems)

    def test_interleaved_summary_before_the_last_outcome_is_refused(self):
        for label, line in (("matching so far", PASS_SUMMARY.replace("2 passed", "1 passed")), ("final counters", PASS_SUMMARY)):
            with self.subTest(interleaved=label):
                text = PASSING.replace("test a::y", line + "test a::y")
                results, counts, problems = testsrun.parse_libtest(text)
                self.assertEqual((results, counts), ({"demo::a::x": "ok"}, {"passed": 1, "failed": 0, "ignored": 0}))
                self.assertIn("suite demo has a duplicate result summary", problems)
                self.assertEqual(len(problems), 2, problems)  # and the counters disagree
        harmless = PASSING.replace("test a::y", "child: " + PASS_SUMMARY + "test a::y")
        self.assertEqual(testsrun.parse_libtest(harmless), testsrun.parse_libtest(PASSING))

    def test_shown_output_of_passing_tests_cannot_add_a_result_or_summary(self):
        """The Long items run with --show-output, so passing tests' output is printed before the summary."""
        shown = lambda output: (HEADER + PASS_BODY + "successes:\n\n---- a::x stdout ----\n" + output +
                                "\n\nsuccesses:\n    a::x\n    a::y\n\n" + PASS_SUMMARY)
        self.assertEqual(testsrun.parse_libtest(shown("public fixture output\n")), testsrun.parse_libtest(PASSING))
        self.assertEqual(testsrun.parse_libtest(shown("test fake ... ok\n")), testsrun.parse_libtest(PASSING))
        self.assertEqual(testsrun.parse_libtest(shown(PASS_SUMMARY))[2], ["suite demo has a duplicate result summary"])

    def test_a_closing_success_list_must_name_every_passing_test(self):
        """libtest lists all passing tests with --show-output; an omitted or added name is not its own close."""
        complete = (HEADER + PASS_BODY + "successes:\n\n---- a::x stdout ----\npublic fixture output\n"
                    "\n\nsuccesses:\n    a::x\n    a::y\n\n" + PASS_SUMMARY)
        self.assertEqual(testsrun.parse_libtest(complete), testsrun.parse_libtest(PASSING))
        for label, old, new in (("omitted", "    a::x\n    a::y\n", "    a::x\n"),
                                ("added", "    a::y\n", "    a::y\n    a::z\n"),
                                ("another name, same length", "    a::y\n", "    a::z\n"),
                                ("a repeated name, same length", "    a::y\n", "    a::x\n")):
            with self.subTest(name=label):
                results, _, problems = testsrun.parse_libtest(complete.replace(old, new))
                self.assertEqual(results, PASS_RESULTS)
                self.assertEqual(problems, ["suite demo: successes: name list differs from named outcomes"])
                self.assertEqual(testcheck.item_problems(CARGO_ITEM, run_record(results, 0, problems), set()),
                                 ["core: " + problems[0]])

    SPLIT = ("     Running tests/twin_crash.rs (target/debug/deps/twin_crash-0123456789abcdef)\n\nrunning 2 tests\n"
             "test records::crash_at_head_q1 ... ok\n"
             "test records::second_crash_at_stale_record_q3 ... listener probe refused: public fixture\nFAILED\n"
             "\nfailures:\n\n---- records::second_crash_at_stale_record_q3 stdout ----\npublic fixture\n\n"
             "failures:\n    records::second_crash_at_stale_record_q3\n\n" + FAIL_SUMMARY)

    def test_genuine_split_failure_names_its_test(self):
        """The shape of the retained Machinery-1 twin-crash logs."""
        self.assertEqual(testsrun.parse_libtest(self.SPLIT), (
            {"twin_crash::records::crash_at_head_q1": "ok",
             "twin_crash::records::second_crash_at_stale_record_q3": "failed"},
            {"passed": 1, "failed": 1, "ignored": 0}, []))

    def test_split_prefix_without_its_adjacent_verdict_is_refused(self):
        for label, middle in (("verdict gone", ""), ("blank line", "\nFAILED\n"), ("more output", "more output\nFAILED\n"),
                              ("indented verdict", " FAILED\n"), ("verdict with text", "FAILED (exit 1)\n"),
                              ("lower case", "failed\n"), ("ok verdict", "ok\n"), ("summary instead", FAIL_SUMMARY)):
            with self.subTest(middle=label):
                text = self.SPLIT.replace("public fixture\nFAILED\n", "public fixture\n" + middle, 1)
                results, _, problems = testsrun.parse_libtest(text)
                self.assertEqual(results, {"twin_crash::records::crash_at_head_q1": "ok"})
                self.assertTrue(any("do not match its summary" in p for p in problems), problems)

    def test_split_prefix_may_carry_summary_shaped_text(self):
        for output in ("test result: ok. 2 passed; 0 failed; 0 ignored", "running 9 tests", "ok so far"):
            with self.subTest(output=output):
                text = self.SPLIT.replace("listener probe refused: public fixture", output)
                self.assertEqual(testsrun.parse_libtest(text), testsrun.parse_libtest(self.SPLIT))
                alone = text.replace(output + "\nFAILED\n", output + "\n")
                self.assertTrue(any("do not match its summary" in p for p in testsrun.parse_libtest(alone)[2]))

    def test_a_complete_verdict_is_not_overridden_by_a_following_verdict_line(self):
        text = self.SPLIT.replace("listener probe refused: public fixture\nFAILED\n", "ok\nFAILED\n")
        results, _, problems = testsrun.parse_libtest(text)
        self.assertEqual(results["twin_crash::records::second_crash_at_stale_record_q3"], "ok")
        self.assertTrue(any("do not match its summary" in p for p in problems), problems)


class LibtestHiddenSuiteTests(unittest.TestCase):
    """Two test programs share their test names and only `a`'s failure is a listed known failure. The closing block
    of `b` must never finish `a`, or the new failure in `b` is hidden (review-opus-rules M1)."""

    QUARANTINE = {"a::m::y"}
    HEADER_A, HEADER_B = ("     Running tests/%s.rs (target/debug/deps/%s-0123456789abcdef)\n" % (name, name)
                          for name in "ab")
    OPEN = ("\nrunning 2 tests\ntest m::x ... ok\ntest m::y ... FAILED\n\nfailures:\n\n---- m::y stdout ----\n"
            "public fixture output\n")
    CLOSE = "\nfailures:\n    m::y\n\n" + FAIL_SUMMARY
    HINT = "\nerror: test failed, to rerun pass `--test %s`\n"
    DOC = "   Doc-tests demo\n\nrunning 0 tests\n\n" + PASS_SUMMARY.replace("2 passed", "0 passed") + "\n"
    END = "error: 2 targets failed:\n    `--test a`\n    `--test b`\n"
    SUITE_B = HEADER_B + OPEN + CLOSE + HINT % "b" + DOC + END

    def refused(self, text, results, expected):
        found, _, problems = testsrun.parse_libtest(text)
        self.assertEqual(problems, expected)
        self.assertEqual(found, results)
        self.assertTrue(testcheck.item_problems(CARGO_ITEM, run_record(found, 101, problems), self.QUARANTINE))

    def test_two_complete_suites_keep_their_own_failures(self):
        text = self.HEADER_A + self.OPEN + self.CLOSE + self.HINT % "a" + self.SUITE_B
        results = {"a::m::x": "ok", "a::m::y": "failed", "b::m::x": "ok", "b::m::y": "failed"}
        self.assertEqual(testsrun.parse_libtest(text), (results, {"passed": 2, "failed": 2, "ignored": 0}, []))
        record = run_record(results, 101)
        self.assertTrue(testcheck.item_problems(CARGO_ITEM, record, self.QUARANTINE))  # b::m::y is not listed
        self.assertEqual(testcheck.item_problems(CARGO_ITEM, record, self.QUARANTINE | {"b::m::y"}), [])

    def test_a_crash_in_the_failure_details_cannot_borrow_the_next_suites_close(self):
        crash = (self.HINT % "a" + "\nCaused by:\n  process didn't exit successfully: `target/debug/deps/a` "
                 "(signal: 6, SIGABRT: process abort signal)\n")
        self.refused(self.HEADER_A + self.OPEN + crash + self.SUITE_B,
                     {"a::m::x": "ok", "a::m::y": "failed", "b::m::x": "ok", "b::m::y": "failed"},
                     ["suite a ended without a result summary (crash or abort)"])

    def test_child_output_in_front_of_a_suite_header_cannot_hide_that_suite(self):
        """The leftover child's `bye` makes b's header unreadable, so a's second summary has to be refused."""
        text = self.HEADER_A + self.OPEN + self.CLOSE + self.HINT % "a" + "bye" + self.SUITE_B
        self.refused(text, {"a::m::x": "ok", "a::m::y": "failed"},
                     ["suite a has a duplicate result summary", "suite a has test outcomes after its result summary"])

    def test_a_known_failure_in_the_last_suite_is_accepted_before_cargos_target_list(self):
        """M2: cargo's indented target line follows the real close of the last suite."""
        text = FAILING + "\nerror: test failed, to rerun pass `--lib`\n\nerror: 1 target failed:\n    `--lib`\n"
        self.assertEqual(testsrun.parse_libtest(text), testsrun.parse_libtest(FAILING))
        self.assertEqual(testcheck.item_problems(CARGO_ITEM, parsed_record(text, 101), {"demo::a::y"}), [])


class LibtestOpenDefectTests(unittest.TestCase):
    """Red on GATES-FIX-1: each text is accepted without a problem. Land with the parser fix."""

    def test_captured_summary_cannot_complete_a_killed_suite(self):
        """The binary dies in its failure details; the only summary is text the failing test printed."""
        killed = HEADER + FAIL_OPEN + FAIL_SUMMARY
        self.assertEqual(testsrun.parse_libtest(FAILING)[2], [])
        self.assertTrue(testsrun.parse_libtest(killed)[2])
        self.assertTrue(testcheck.item_problems(CARGO_ITEM, parsed_record(killed, 101), {"demo::a::y"}))

    def test_outcomes_after_a_suites_summary_are_refused(self):
        self.assertTrue(testsrun.parse_libtest(PASSING + "\nrunning 1 test\ntest b::z ... FAILED\n")[2])

    def test_outcomes_before_any_suite_header_are_refused(self):
        self.assertTrue(testsrun.parse_libtest("running 1 test\ntest b::z ... FAILED\n" + PASSING)[2])

    def test_truncated_or_altered_terminal_summary_is_refused(self):
        for tail in ("", "X\n", "; 0 measu"):
            with self.subTest(tail=tail):
                text = HEADER + PASS_BODY + "test result: ok. 2 passed; 0 failed; 0 ignored" + tail
                self.assertTrue(testsrun.parse_libtest(text)[2])


class TierConfigTests(unittest.TestCase):
    def test_unknown_item_and_top_level_keys_are_refused(self):
        with self.assertRaisesRegex(ValueError, "unknown.*path"):
            testsrun.validate_items([dict(id="x", tier="long", kind="cargo", timeout=1, path=["x/"])])
        with self.assertRaisesRegex(ValueError, "unknown.*tests"):
            testsrun.load_items(text="tests = []")


class ProfileIdentityTests(unittest.TestCase):
    def test_profile_namespace_preserves_outcomes_and_duplicate_detection(self):
        item={"id":"proto", "kind":"cargo", "tier":"fast", "timeout":10,
              "identity_namespace":"V2_DEV_2_PROTO"}
        plain, counts, problems=testsrun.parse_libtest(SUITE+DOCTESTS)
        scoped, scoped_counts, scoped_problems=testsrun.parse(item,SUITE+DOCTESTS)
        self.assertEqual(scoped_counts,counts)
        self.assertEqual(scoped_problems,problems)
        self.assertEqual(scoped,{"V2_DEV_2_PROTO::"+key:value for key,value in plain.items()})
        self.assertFalse(set(scoped)&set(plain))
        duplicate=SUITE.replace("test a::known ... FAILED", "test a::ok_case ... FAILED")
        self.assertTrue(any("duplicate test identity" in p for p in testsrun.parse(item,duplicate)[2]))
        self.assertEqual(testsrun.item_config(item)["identity_namespace"],"V2_DEV_2_PROTO")

    def test_invalid_namespaces_reject(self):
        for value in ("", "a::b", 1, None, "a b"):
            with self.assertRaises(ValueError):
                testsrun.validate_items([{"id":"x","kind":"cargo","tier":"fast","timeout":1,
                                          "identity_namespace":value}])


def run_record(results, exit_code=101, problems=()):
    return {"results": results, "exit_code": exit_code, "timed_out": False, "harness_problems": list(problems)}


KILLED_AFTER_FIRST = ("     Running unittests src/lib.rs (target/debug/deps/demo-0123456789abcdef)\n\nrunning 1 test\n"
                      "test a::known ... FAILED\n\nfailures:\n\nfailures:\n    a::known\n\n"
                      "test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out\n\n")


class ExplainedExitTests(unittest.TestCase):
    item = {"id": "core", "kind": "cargo", "timeout": 10}

    def test_unittest_expected_failure_keeps_its_own_outcome(self):
        text = ("test_known (m.T.test_known) ... expected failure\n\n" + "-" * 70 +
                "\nRan 1 test in 0.001s\n\nOK (expected failures=1)\n")
        results, counts, problems = testsrun.parse_unittest(text, "fixture")
        self.assertEqual(problems, [])
        self.assertEqual(results, {"fixture::m.T.test_known": "expected_failure"})
        self.assertEqual(counts, {"passed": 0, "failed": 0, "ignored": 0, "expected_failures": 1})

    def test_nonzero_exit_needs_every_failure_quarantined_and_no_harness_problem(self):
        quarantine = {"demo::a::known"}
        ok = run_record({"demo::a::known": "failed", "demo::a::ok": "ok"})
        self.assertEqual(testcheck.item_problems(self.item, ok, quarantine), [])
        unlisted = run_record({"demo::a::known": "failed", "demo::a::other": "failed"})
        self.assertTrue(testcheck.item_problems(self.item, unlisted, quarantine))
        build = run_record({"demo::a::known": "failed"}, problems=["cargo reported a build or harness error"])
        self.assertTrue(any("not fully explained" in p for p in testcheck.item_problems(self.item, build, quarantine)))

    def test_only_the_runner_failure_status_is_explained_by_quarantine(self):
        """R-4: a command killed after one complete, quarantined suite is never green."""
        results, _, problems = testsrun.parse_libtest(KILLED_AFTER_FIRST)
        self.assertEqual(problems, [])
        quarantine = {"demo::a::known"}
        self.assertTrue(any("no tests passed" in issue for issue in
                            testcheck.item_problems(self.item, run_record(results, 101, problems), quarantine)))
        for code in (-9, -15, 137, 127, 1, 2, 255):
            with self.subTest(exit=code):
                found = testcheck.item_problems(self.item, run_record(results, code, problems), quarantine)
                self.assertTrue(any("not the cargo test-failure status" in p for p in found), found)
        python = {"id": "py", "kind": "python-unittest", "timeout": 10}
        record = run_record({"py::t.T.test_a": "failed", "py::t.T.test_b": "ok"}, 1)
        self.assertEqual(testcheck.item_problems(python, record, {"py::t.T.test_a"}), [])
        for code in (101, -9, 137):
            record = run_record({"py::t.T.test_a": "failed"}, code)
            self.assertTrue(testcheck.item_problems(python, record, {"py::t.T.test_a"}), code)
        self.assertTrue(testcheck.item_problems({"id": "x", "timeout": 1}, run_record(results, 101), quarantine))

    def test_doctest_regression_is_not_green(self):
        results, _, problems = testsrun.parse_libtest(DOCTESTS)
        record = run_record(results, problems=problems)
        found = testcheck.item_problems(self.item, record, set())
        self.assertTrue(found)


class LongDebtTests(unittest.TestCase):
    def setUp(self):
        self.saved = (testsrun.load_items, testsrun.run_item, knownfail.load)
        entry = {"test": "demo::a::known", "reason": "r", "impact": "no-guarantee-impact",
                 "expires": (common.today().fromordinal(common.today().toordinal() + 5)).isoformat()}
        knownfail.load = lambda path=None: [entry]
        testsrun.load_items = lambda path=None, text=None: [{"id": "long-item", "tier": "long", "kind": "cargo",
                                                             "timeout": 10, "workspace": "w"}]
        testsrun.run_item = lambda item, offline, raw=None: dict(
            run_record({"demo::a::known": "failed", "demo::a::ok": "ok"}), id=item["id"], seconds=0.1,
            counts={"passed": 1, "failed": 1, "ignored": 0}, config=testsrun.item_config(item))

    def tearDown(self):
        testsrun.load_items, testsrun.run_item, knownfail.load = self.saved

    def test_quarantined_long_failure_is_debt_not_pass(self):
        result = testcheck.tests_check("long", True)
        self.assertEqual(result.status, "debt", result.summary)

    def test_long_stops_after_first_debt_and_names_unstarted_items(self):
        first = testsrun.load_items()[0]
        with mock.patch.object(testsrun, "load_items", return_value=[first, dict(first, id="later")]), \
                mock.patch.object(testsrun, "run_item", wraps=testsrun.run_item) as run:
            result = testcheck.tests_check("long", True, fail_fast=True)
        run.assert_called_once_with(first, True, None)
        self.assertEqual(result.status, "debt")
        self.assertEqual(result.details["items"][0]["quarantined"], ["demo::a::known"])
        self.assertEqual(result.details["failed_item"], first["id"])
        self.assertEqual(result.details["unstarted"], ["later"])

    def test_diagnostic_long_remains_exhaustive(self):
        first = testsrun.load_items()[0]
        with mock.patch.object(testsrun, "load_items", return_value=[first, dict(first, id="later")]), \
                mock.patch.object(testsrun, "run_item", wraps=testsrun.run_item) as run:
            result = testcheck.tests_check("long", True)
        self.assertEqual(run.call_count, 2)
        self.assertIsNone(result.details["failed_item"])
        self.assertEqual(result.details["unstarted"], [])



    def test_debt_record_cannot_satisfy_a_long_obligation(self):
        item = testsrun.load_items()[0]
        result = testcheck.tests_check("long", True)
        freeze = {"candidate": "c" * 40, "tree": "t" * 40}
        source = {"head": freeze["candidate"], "head_tree": freeze["tree"], "dirty": False}
        record = {"tier": "long", "result": "debt", "source": source, "source_final": source,
                  "source_validation": {"unchanged": True}, "config_sha384": {}, "checks": [result.as_dict()]}
        problems = longev.validate(record, [item], freeze, {}, bundle=None)
        self.assertTrue(any("not a passing long-tier record" in p for p in problems), problems)
        record["result"] = "pass"  # even a forged top-level result does not help
        self.assertTrue(longev.validate(record, [item], freeze, {}, bundle=None))


class LivePassRequiredTests(unittest.TestCase):
    """review-opus-rules M3: a live Fast or Full item passes only with at least one real pass."""

    def check(self, tier, kind, results, code, listed=()):
        item = {"id": "live", "tier": tier, "kind": kind, "timeout": 10}
        entries = [{"test": test, "reason": "r", "impact": "no-guarantee-impact",
                    "expires": common.today().fromordinal(common.today().toordinal() + 5).isoformat()} for test in listed]
        run = dict(run_record(results, code), id="live")
        with mock.patch.object(testsrun, "load_items", return_value=[item]), \
                mock.patch.object(testcheck.itemparallel, "run_items", return_value=[run]), \
                mock.patch.object(knownfail, "load", return_value=entries):
            result = testcheck.tests_check(tier, True, only=["live"])
        return result.status, result.details["problems"]

    def test_a_run_without_a_real_pass_fails_and_one_pass_accepts_it(self):
        for label, kind, results, code, listed in (
                ("only skips", "python-unittest", {"live::t.T.test_a": "ignored", "live::t.T.test_b": "ignored"}, 0, ()),
                ("only expected failures", "python-unittest", {"live::t.T.test_a": "expected_failure"}, 0, ()),
                ("only ignored tests", "cargo", {"demo::a::x": "ignored"}, 0, ()),
                ("only a known failure", "cargo", {"demo::a::known": "failed"}, 101, ["demo::a::known"]),
                ("a known failure and a skip", "python-unittest",
                 {"live::t.T.test_a": "failed", "live::t.T.test_b": "ignored"}, 1, ["live::t.T.test_a"])):
            for tier in ("fast", "full"):
                with self.subTest(run=label, tier=tier):
                    self.assertEqual(self.check(tier, kind, results, code, listed), ("fail", ["live: no tests passed"]))
                    passing = dict(results, **{"live::t.T.test_pass": "ok"})
                    self.assertEqual(self.check(tier, kind, passing, code, listed), ("pass", []))

    def test_a_passing_sibling_cannot_cover_an_item_without_a_real_pass(self):
        """review-sol M3: the rule holds for each item, in either order, and not for the tier as a whole."""
        items = [{"id": name, "tier": "fast", "kind": "python-unittest", "timeout": 10} for name in ("live", "sibling")]
        good = dict(run_record({"sibling::t.T.test_pass": "ok"}, 0), id="sibling")
        for tier in ("fast", "full"):
            for label, status, expected in (("no pass", "ignored", ("fail", ["live: no tests passed"])),
                                            ("one pass", "ok", ("pass", []))):
                run = dict(run_record({"live::t.T.test_a": status}, 0), id="live")
                for order in (1, -1):
                    with self.subTest(tier=tier, run=label, order=order), \
                            mock.patch.object(testsrun, "load_items", return_value=items[::order]), \
                            mock.patch.object(testcheck.itemparallel, "run_items", return_value=[run, good][::order]), \
                            mock.patch.object(knownfail, "load", return_value=[]):
                        result = testcheck.tests_check(tier, True, only=["live", "sibling"])
                        self.assertEqual((result.status, result.details["problems"]), expected)


# GATE-COVERAGE (audit4 E4-opus-01): which relay Full items run a libtest identity. The model covers exactly the Cargo
# target selectors and libtest options the relay items use (value = number of operands); any other one fails the test
# instead of being guessed. libtest filters and skips are substrings, or exact names with --exact.
_CARGO_ARGS = {"--workspace": 0, "--lib": 0, "--no-default-features": 0, "--jobs=1": 0, "-p": 1, "--test": 1,
               "--features": 1}
_LIBTEST_FLAGS = {"--exact", "--ignored", "--show-output"}
PG = "sigrelay-relay-postgres"
XIDS_UNITS = [(PG, "lib", "maintenance::xids::tests::" + name) for name in (
    "c8twin_d2_the_owed_head_adds_one_block_and_at_a_batch_boundary_one_freeze",
    "c8twin_d2_every_outstanding_retiring_slot_and_one_head_are_counted")]
# Other library tests and one test of each conformance module the workspace items skip, in both profiles.
CONTROLS = [(PG, "lib", "round::xid::tests::constants_match_design"),
            (PG, "lib", "maintenance::host::tests::fix_e_boot_cache_retries_a_failed_load_and_keeps_success"),
            (PG, "test:conformance", "xids::every_block_runs_at_its_position_with_its_design_xid_count"),
            (PG, "test:conformance",
             "rounds::move_recovery::move_handover_allocation_failure_closes_serving_before_release"),
            (PG, "test:conformance",
             "relay_clock::the_startup_baseline_is_written_after_the_miss_and_before_any_burn_then_installed"),
            (PG, "test:conformance",
             "control_regressions::noninherited_role_membership_refuses_startup_attach_and_tick"),
            (PG, "test:conformance", "recovery::failure::a_passing_backend_check_resets_the_worker_refusal_counter")]


def _runs(item, package, target, name):
    """Whether `cargo test` with the item's configuration runs the non-ignored test `name` of `package`'s `target`
    ("lib" or "test:NAME")."""
    args, packages, targets, index = item.get("args", []), set(), set(), 0
    while index < len(args):
        if args[index] not in _CARGO_ARGS:
            raise AssertionError("unmodelled Cargo argument %s in %s" % (args[index], item["id"]))
        if args[index] == "-p":
            packages.add(args[index + 1])
        elif args[index] in ("--lib", "--test"):
            targets.add("lib" if args[index] == "--lib" else "test:" + args[index + 1])
        index += 1 + _CARGO_ARGS[args[index]]
    flags = {f for f in item.get("filters", []) if f.startswith("-")}
    if flags - _LIBTEST_FLAGS:
        raise AssertionError("unmodelled libtest option in %s" % item["id"])
    if (packages and package not in packages) or (targets and target not in targets) or "--ignored" in flags:
        return False
    hit = (lambda p: p == name) if "--exact" in flags else (lambda p: p in name)
    names = [f for f in item.get("filters", []) if not f.startswith("-")]
    return (not names or any(map(hit, names))) and not any(map(hit, item.get("skip", [])))


def _relay_items(tier, namespace):
    return [i for i in testsrun.items_for(tier, testsrun.load_items()) if i["kind"] == "cargo" and
            i.get("workspace") == "relay" and i.get("identity_namespace") == namespace]



class PromotionFailureTests(unittest.TestCase):
    def assert_global_hold(self, raw, code, kind, expected_results):
        first = {"id": "long-a", "kind": kind, "tier": "long", "workspace": "core", "timeout": 60}
        results, _, problems = testsrun.parse(first, raw)
        self.assertEqual(list(results.values()).count("failed"), expected_results)
        run = {"id": first["id"], "exit_code": code, "timed_out": False,
               "results": results, "harness_problems": problems,
               "raw_log": {"file": "long.log", "sha384": common.sha384_bytes(raw.encode())}}
        source = {"head": "b" * 40, "head_tree": "c" * 40, "dirty": False}
        check = {"name": "tests:long", "status": "fail",
                 "details": {"items": [run], "failed_item": "long-a", "unstarted": ["long-b"]}}
        record = {"tier": "long", "result": "fail", "source": source, "source_final": source,
                  "source_validation": {"unchanged": True}, "config_sha384": {}, "checks": [check]}
        bundle = evbundle.Bundle("long.json", json.dumps(record).encode(), "long.d", {"long.log": raw.encode()})
        freeze = {"candidate": source["head"], "tree": source["head_tree"]}
        args = SimpleNamespace(expect_main="a" * 40, expect_dev=source["head"])
        with mock.patch.object(mergeflow, "run_tier", return_value=(1, bundle)), \
                self.assertRaises(mergeflow.GateFailed) as err:
            mergeflow._long(freeze, "/unused", [first, dict(first, id="long-b")], {}, None, [])
        with mock.patch.dict(os.environ, SIGRELAY_PROMOTION_FAILURE_RECEIPT="/unused/failure.json"), \
                mock.patch.object(common, "write_json") as write, mock.patch.object(common, "fsync_file"), \
                mock.patch.object(common, "fsync_dir"):
            devmerge.failure_receipt(args, {"gate_failure": err.exception}, "/unused/retained")
        result = write.call_args.args[1]
        self.assertIs(result["global"], True)
        self.assertIsNone(result["failed_item"])
        self.assertEqual(result["diagnostic_item"], "long-a")
        self.assertEqual(result["unstarted"], ["long-b"])

    def test_missing_runner_after_preflight_keeps_global_hold(self):
        self.assert_global_hold("command unavailable\n", 127, "cargo", 0)

    def test_named_test_failure_keeps_global_hold(self):
        self.assert_global_hold(DOCTESTS, 101, "cargo", 1)

    def test_named_unittest_error_keeps_global_hold(self):
        raw = ("test_write (checks.DiskTests.test_write) ... ERROR\n\n"
               "======================================================================\n"
               "ERROR: test_write (checks.DiskTests.test_write)\n"
               "----------------------------------------------------------------------\n"
               "OSError: [Errno 28] No space left on device\n\n"
               "----------------------------------------------------------------------\n"
               "Ran 1 test in 0.001s\n\nFAILED (errors=1)\n")
        self.assert_global_hold(raw, 1, "python-unittest", 1)


class RelayFullPartitionTests(unittest.TestCase):
    PROFILES = ((None, "relay-default"), ("V2_DEV_2_PROTO", "relay-proto"))

    def relay_items(self, tier, namespace):
        return _relay_items(tier, namespace)

    def test_the_maintenance_xids_unit_tests_run_in_exactly_one_full_item_per_profile(self):
        """GATE-COVERAGE (audit4 E4-opus-01): the substring skip `xids::` of both workspace Full items also removed the
        library's maintenance::xids unit tests (C8D2-ASTRA-05/-07), and no other Full item built the library tests, so
        `scripts/merge` never ran them. Each now runs in exactly one Full item per profile; the controls keep exactly
        one, and Fast is unchanged (relay-*-fast still runs each once)."""
        for namespace, _ in self.PROFILES:
            for tier in ("full", "fast"):
                items = self.relay_items(tier, namespace)
                for package, target, name in XIDS_UNITS + CONTROLS:
                    if tier == "fast" and target != "lib":
                        continue  # Fast skips some conformance modules by design (Full-only cases)
                    with self.subTest(namespace=namespace, tier=tier, test=name):
                        self.assertEqual(len([i for i in items if _runs(i, package, target, name)]), 1,
                                         [i["id"] for i in items if _runs(i, package, target, name)])

    def test_the_library_item_runs_what_the_workspace_full_item_skips(self):
        """The -lib item's filters are the workspace item's skips, so a later skip added for the conformance binary
        keeps any library test it also matches in Full."""
        for namespace, prefix in self.PROFILES:
            items = {i["id"]: i for i in self.relay_items("full", namespace)}
            workspace, lib = items[prefix + "-full"], items[prefix + "-full-lib"]
            self.assertEqual(lib["filters"], workspace["skip"])
            self.assertEqual(lib["args"][:3], ["-p", PG, "--lib"])
            self.assertEqual(lib["args"][3:], workspace["args"][1:])  # the same profile features


class RequiredCheckTests(unittest.TestCase):
    """GATE-COVERAGE r3 (round 2 GC-01): a required check must pass whenever its configured item runs."""

    @staticmethod
    def run_record(results, code=0):
        return {"results": results, "harness_problems": [], "timed_out": False, "exit_code": code}

    def test_a_skipped_failed_or_missing_required_check_fails_its_item_even_when_quarantined(self):
        start, tests = testcheck.REQUIRED["machinery"]
        item = {"id": "machinery", "kind": "python-unittest", "start": start, "timeout": 300}
        ok = {test: "ok" for test in tests}
        self.assertEqual(testcheck.item_problems(item, self.run_record(ok), set()), [])
        for status, word in (("ignored", "was skipped"), ("failed", "failed"), (None, "did not run")):
            with self.subTest(status=status):
                results = dict(ok)
                if status is None:
                    del results[tests[0]]
                else:
                    results[tests[0]] = status
                found = testcheck.item_problems(item, self.run_record(results, 1 if status == "failed" else 0),
                                                {tests[0]})  # a known-failure entry does not excuse it
                self.assertIn("machinery: required check %s %s" % (tests[0], word), found)

    def test_only_the_configured_item_is_bound(self):
        """Fixture items reuse the id with their own start (the overlap tests); the configured item keeps its start."""
        start, _ = testcheck.REQUIRED["machinery"]
        item = {"id": "machinery", "kind": "python-unittest", "start": "/tmp/fixture", "timeout": 300}
        self.assertEqual(testcheck.item_problems(item, self.run_record({"machinery::t.T.test_ok": "ok"}), set()), [])
        configured = {i["id"]: i for i in testsrun.load_items()}
        for item_id, (start, _) in testcheck.REQUIRED.items():
            self.assertEqual(configured[item_id]["start"], start, item_id)


class RegistryTests(unittest.TestCase):
    """GATE-COVERAGE r4 (F6-gpt-01): an empty, renamed or partial registry must fail the gate, not pass it with
    zero tests or without its required items."""

    @staticmethod
    def passing(items, *args, **kwargs):
        """Passing runs for every item, including the required checks of the configured required items."""
        rows = []
        for item in items:
            start, tests = testcheck.REQUIRED.get(item["id"], (None, ()))
            results = {"%s::t.T.test_ok" % item["id"]: "ok"}
            if item.get("start") == start:
                results.update((test, "ok") for test in tests)
            rows.append({"id": item["id"], "results": results, "exit_code": 0, "timed_out": False,
                         "harness_problems": [], "counts": {"passed": len(results), "failed": 0, "ignored": 0}})
        return rows

    def tier(self, tier, registry, only=None, paths=None):
        with mock.patch.object(testcheck.testsrun, "load_items", return_value=registry), \
                mock.patch.object(testcheck.itemparallel, "run_items", side_effect=self.passing) as runs, \
                mock.patch.object(testcheck.pathtriggers, "changed_paths", return_value=paths), \
                mock.patch.object(testcheck.knownfail, "load", return_value=[]):
            return testcheck.tests_check(tier, True, only=only), runs

    def test_an_empty_renamed_or_extended_registry_is_refused_when_loaded(self):
        text = Path(testsrun.TIERS_PATH).read_text(encoding="utf-8")
        for label, broken in (("renamed headers", text.replace("[[test]]", "[[tests]]")), ("empty list", "test = []\n"),
                              ("comment only", "# no items\n"), ("unknown table", text + '\n[[extra]]\nid = "x"\n')):
            with self.subTest(registry=label):
                with self.assertRaises(ValueError):
                    testsrun.load_items(text=broken)
        minimal = '[[test]]\nid = "x"\ntier = "fast"\nkind = "python-unittest"\nstart = "s"\ntimeout = 5\n'
        self.assertEqual(testsrun.load_items(text=minimal),  # GC-04: an exact positive control, not a count
                         [{"id": "x", "tier": "fast", "kind": "python-unittest", "start": "s", "timeout": 5}])
        self.assertEqual(testsrun.load_items(text=text), testsrun.load_items())

    def test_an_unrestricted_tier_without_its_required_items_fails_before_running(self):
        items = testsrun.load_items()
        cases = {
            "no machinery": ([i for i in items if i["id"] != "machinery"], ("fast", "full")),
            "machinery moved": ([dict(i, start="scripts/elsewhere") if i["id"] == "machinery" else i for i in items],
                                ("fast", "full")),
            "no network item": ([i for i in items if i["id"] != "network-build-boundaries"], ("full",)),
        }
        for label, (registry, failing) in cases.items():
            for tier in ("fast", "full"):
                with self.subTest(registry=label, tier=tier):
                    result, runs = self.tier(tier, registry, paths=["scripts/check"])
                    if tier in failing:
                        self.assertEqual(result.status, "fail", result.summary)
                        self.assertIn("required item", result.summary)
                        runs.assert_not_called()
                    else:
                        self.assertEqual(result.status, "pass", result.summary)
        result, _ = self.tier("full", items)
        self.assertEqual(result.status, "pass", result.summary)  # the configured registry

    def test_in_the_product_tree_required_items_are_checked_even_without_their_start(self):
        """GATE-COVERAGE r5 (round 4 F6-gpt-01): the product's own sources mark the product tree; there a missing
        required item is refused whether or not its start directory exists. Synthetic repositories (no marker, no
        start directory) are not."""
        without = [i for i in testsrun.load_items() if i["id"] != "machinery"]
        for markers, expected in (((), []), (("spec/v2.md",), ["machinery"]), (("relay/Cargo.toml",), ["machinery"])):
            with self.subTest(markers=markers):
                root = helpers.tmpdir(self)
                for marker in markers:
                    helpers.write(root, marker, "x\n")
                found = testsrun.required_item_problems(without, "full", root=root)
                self.assertEqual([p.split()[2] for p in found], expected, found)

    def test_a_product_checkout_without_machinery_and_its_tests_fails_fast_and_full(self):
        """The reviewer's exact case, red on 79362acd: a scratch product checkout (its spec and Cargo workspaces
        present) from which both scripts/tests and the machinery item are gone. Unrestricted Fast and Full, run by the
        checkout's own gate with passing runs for every remaining item, must fail; the same tree without the product
        sources (a synthetic repository) still passes."""
        root = Path(helpers.tmpdir(self))
        listed = common.git("ls-files", "-z", "--cached", "--others", "--exclude-standard", cwd=common.ROOT).split("\0")
        for rel in listed:
            if rel.startswith(("scripts/", "gates/")) and not rel.startswith("scripts/tests/") and \
                    Path(common.ROOT, rel).is_file():
                (root / rel).parent.mkdir(parents=True, exist_ok=True)
                (root / rel).write_bytes(Path(common.ROOT, rel).read_bytes())
        tiers = root / "gates/tiers.toml"
        text = tiers.read_text(encoding="utf-8")
        block = text[text.index('[[test]]\nid = "machinery"'):]
        block = block[:block.index("[[test]]", 1)]
        tiers.write_text(text.replace(block, ""), encoding="utf-8")
        helpers.git(str(root), "init", "-q")
        helpers.git(str(root), "add", "-A")
        script = (
            "import json, sys\nsys.path.insert(0, 'scripts')\nfrom unittest import mock\n"
            "from lib import itemparallel, knownfail, pathtriggers, testcheck\n"
            "def passing(items, *a, **k):\n"
            "    rows = []\n"
            "    for i in items:\n"
            "        start, tests = testcheck.REQUIRED.get(i['id'], (None, ()))\n"
            "        results = {i['id'] + '::t.T.test_ok': 'ok'}\n"
            "        results.update((t, 'ok') for t in (tests if i.get('start') == start else ()))\n"
            "        rows.append({'id': i['id'], 'results': results, 'exit_code': 0, 'timed_out': False,\n"
            "                     'harness_problems': []})\n"
            "    return rows\n"
            "with mock.patch.object(itemparallel, 'run_items', side_effect=passing), \\\n"
            "        mock.patch.object(pathtriggers, 'changed_paths', return_value=None), \\\n"
            "        mock.patch.object(knownfail, 'load', return_value=[]):\n"
            "    print(json.dumps({t: testcheck.tests_check(t, True).status for t in ('fast', 'full')}))\n")
        outcomes = {}
        for label in ("synthetic", "product"):
            if label == "product":
                for marker in ("spec/v2.md", "core/Cargo.toml", "relay/Cargo.toml"):  # the product's own sources
                    helpers.write(str(root), marker, "x\n")
            code, out = helpers.run_py(self, str(root), script)
            self.assertEqual(code, 0, out)
            outcomes[label] = json.loads(out.strip().splitlines()[-1])
        self.assertEqual(outcomes, {"synthetic": {"fast": "pass", "full": "pass"},
                                    "product": {"fast": "fail", "full": "fail"}})
        self.assertEqual(sorted(testsrun.PRODUCT_MARKERS), ["core/Cargo.toml", "relay/Cargo.toml", "spec/v2.md"])

    def test_explicit_selection_and_fast_path_skips_are_preserved(self):
        without = [i for i in testsrun.load_items() if i["id"] != "machinery"]
        result, _ = self.tier("full", without, only=["core-workspace"])
        self.assertEqual(result.status, "pass", result.summary)
        result, _ = self.tier("fast", testsrun.load_items(), paths=["docs/architecture.md"])
        self.assertEqual(result.status, "pass", result.summary)
        self.assertIn("machinery", result.details["path_skipped"])


# GATE-COVERAGE r2 MAINT-SPLIT: measured per-test durations of the maintenance conformance tests (both profiles).
# MAINT-MARGIN-2: the 138 tests of the unsplit -maint items as reconstructed from the MD4 qualification Full r1 logs.
MAINT_DURATIONS = tuple(Path(__file__).resolve().parent / "fixtures" / name
                        for name in ("maint-durations.json", "maint-durations-md4.json"))
# The relay-*-full-maint selection before MAINT-MARGIN-2 split it into relay-*-full-maint and -maint-recovery.
MAINT_UNSPLIT = {"filters": ["rounds::", "xids::", "gate_engine::", "gate_failures::", "regressions::", "recovery::"],
                 "skip": ["recovery::failure::", "recovery::process::"]}
MAINT_BUDGET = 0.6  # of an item's timeout
# Every durations fixture holds exactly these profiles, each with this identity namespace (MAINT-MARGIN-2 review: the
# budget tests must not pass on a fixture that lost a profile).
MAINT_PROFILES = {"default": None, "proto": "V2_DEV_2_PROTO"}


def _maint_profiles(path):
    """[(profile name, profile)] of a durations fixture, in MAINT_PROFILES order. Fails unless the fixture holds exactly
    the MAINT_PROFILES names, each with its identity namespace and a non-empty map of positive durations, so a refresh
    that drops or mislabels a profile turns the budget tests red instead of leaving that profile unchecked."""
    profiles = json.loads(path.read_text(encoding="utf-8")).get("profiles")
    if not isinstance(profiles, dict) or sorted(profiles) != sorted(MAINT_PROFILES):
        raise AssertionError("%s: profiles %s, expected exactly %s" % (
            path.name, sorted(profiles) if isinstance(profiles, dict) else profiles, sorted(MAINT_PROFILES)))
    for name, namespace in MAINT_PROFILES.items():
        profile = profiles[name]
        if not isinstance(profile, dict) or "identity_namespace" not in profile \
                or profile["identity_namespace"] != namespace:
            raise AssertionError("%s: profile %s must have identity_namespace %r" % (path.name, name, namespace))
        durations = profile.get("durations")
        if not isinstance(durations, dict) or not durations or not all(
                isinstance(v, (int, float)) and not isinstance(v, bool) and v > 0 for v in durations.values()):
            raise AssertionError("%s: profile %s needs a non-empty map of positive durations" % (path.name, name))
    return [(name, profiles[name]) for name in MAINT_PROFILES]


def _libtest_span(seconds_by_name, threads):
    """libtest's wall for these tests: it starts them in name order on `threads` workers, each next test on the first
    worker that is free."""
    workers = [0.0] * threads
    for name in sorted(seconds_by_name):
        heapq.heappush(workers, heapq.heappop(workers) + seconds_by_name[name])
    return max(workers)


class RelayMaintBudgetTests(unittest.TestCase):
    def profiles(self):
        """(fixture, profile name, profile) for every expected profile of every durations fixture (both required)."""
        return [(path.name, name, profile) for path in MAINT_DURATIONS for name, profile in _maint_profiles(path)]

    def test_each_fixture_must_hold_both_profiles_with_their_namespaces(self):
        """MAINT-MARGIN-2 review (independent review findings 2 and F1): the budget tests iterate the fixtures' profiles, so a fixture that
        lost one would leave it unchecked. The intact fixtures load; removing or mislabelling either profile in
        either fixture, or emptying its durations, is refused."""
        self.assertEqual(sorted(MAINT_PROFILES.values(), key=str),
                         sorted((namespace for namespace, _ in RelayFullPartitionTests.PROFILES), key=str))
        for path in MAINT_DURATIONS:
            self.assertEqual([name for name, _ in _maint_profiles(path)], list(MAINT_PROFILES))
        mutations = {"no profiles": lambda d: d["profiles"].clear(),
                     "profiles not a map": lambda d: d.__setitem__("profiles", []),
                     "extra profile": lambda d: d["profiles"].__setitem__("other", d["profiles"]["proto"])}
        for name in MAINT_PROFILES:
            other = next(n for n in MAINT_PROFILES if n != name)
            mutations.update({
                "no %s" % name: lambda d, n=name: d["profiles"].pop(n),
                "%s without namespace" % name: lambda d, n=name: d["profiles"][n].pop("identity_namespace"),
                "%s with the %s namespace" % (name, other): lambda d, n=name, o=other:
                    d["profiles"][n].__setitem__("identity_namespace", MAINT_PROFILES[o]),
                "%s without durations" % name: lambda d, n=name: d["profiles"][n].pop("durations"),
                "%s with empty durations" % name: lambda d, n=name: d["profiles"][n]["durations"].clear(),
                "%s with a zero duration" % name: lambda d, n=name:
                    d["profiles"][n]["durations"].__setitem__(sorted(d["profiles"][n]["durations"])[0], 0)})
        with tempfile.TemporaryDirectory() as tmp:
            for path in MAINT_DURATIONS:
                for label, mutate in sorted(mutations.items()):
                    data = json.loads(path.read_text(encoding="utf-8"))
                    mutate(data)
                    copy = Path(tmp) / path.name
                    copy.write_text(json.dumps(data), encoding="utf-8")
                    with self.subTest(fixture=path.name, mutation=label):
                        with self.assertRaises(AssertionError):
                            _maint_profiles(copy)
                        with mock.patch(__name__ + ".MAINT_DURATIONS", (copy,)):
                            for test in ("test_the_schedule_model_reproduces_the_measured_runs",
                                         "test_each_measured_maintenance_test_runs_once_within_its_items_budget"):
                                result = unittest.TestResult()
                                RelayMaintBudgetTests(test).run(result)
                                self.assertFalse(result.wasSuccessful(), test)

    def test_the_schedule_model_reproduces_the_measured_runs(self):
        for fixture, name, profile in self.profiles():
            with self.subTest(fixture=fixture, profile=name):
                self.assertAlmostEqual(_libtest_span(profile["durations"], 4), profile["libtest_seconds"], delta=0.5)

    def test_each_measured_maintenance_test_runs_once_within_its_items_budget(self):
        """GATE-COVERAGE r2 MAINT-SPLIT (the CORE-CLEANUP-1 merge was refused when relay-proto-full-maint hit its
        600 s watchdog; measured exclusive, the unsplit items took 589.6 s and 501.4 s). Every measured test runs in
        exactly one Full item per profile, and each item's simulated libtest wall plus the measured Cargo overhead is
        at most 60% of its timeout, unless one of its tests is longer than that by itself: then the item is bound by
        that test, which no split can shorten."""
        for fixture, _, profile in self.profiles():
            namespace = profile["identity_namespace"]
            overhead = profile["item_wall_seconds"] - profile["libtest_seconds"]
            items = {i["id"]: i for i in _relay_items("full", namespace)}
            shares = {}
            for name, seconds in profile["durations"].items():
                ids = [item_id for item_id, item in items.items() if _runs(item, PG, "test:conformance", name)]
                with self.subTest(fixture=fixture, namespace=namespace, test=name):
                    self.assertEqual(len(ids), 1, ids)
                if len(ids) == 1:
                    shares.setdefault(ids[0], {})[name] = seconds
            for item_id, tests in sorted(shares.items()):
                span = _libtest_span(tests, items[item_id]["test_threads"]) + overhead
                bound = max(MAINT_BUDGET * items[item_id]["timeout"], max(tests.values()) + overhead)
                with self.subTest(fixture=fixture, namespace=namespace, item=item_id):
                    self.assertLessEqual(span, bound + 0.01, "%s: %.1f s > %.1f s" % (item_id, span, bound))

    def test_the_split_maintenance_items_run_exactly_what_the_unsplit_item_ran(self):
        """MAINT-MARGIN-2: relay-*-full-maint-recovery skips relay-*-full-maint's filters on top of the shared skips,
        so for any name exactly one of the two runs it when the unsplit selection did, and neither runs it otherwise.
        Checked on every fixture name, the controls and names that put several of the substrings in one path."""
        names = {name for _, _, profile in self.profiles() for name in profile["durations"]}
        names |= {name for _, target, name in CONTROLS if target == "test:conformance"}
        names |= {"rounds::move_recovery::x", "recovery::startup_regressions::x", "control_regressions::x",
                  "recovery::rounds::x", "xids::recovery::failure::x", "gate_failures::regressions::x",
                  "recovery::process::x", "relay_clock::x", "capacity_engine::recovery::x", "unrelated::x"}
        for namespace, prefix in RelayFullPartitionTests.PROFILES:
            items = {i["id"]: i for i in _relay_items("full", namespace)}
            split = [items[prefix + "-full-maint"], items[prefix + "-full-maint-recovery"]]
            self.assertEqual(split[0]["skip"], MAINT_UNSPLIT["skip"])
            self.assertEqual(split[1]["skip"], MAINT_UNSPLIT["skip"] + split[0]["filters"])
            self.assertEqual(sorted(split[0]["filters"] + split[1]["filters"]), sorted(MAINT_UNSPLIT["filters"]))
            unsplit = dict(split[0], **MAINT_UNSPLIT)
            for name in sorted(names):
                with self.subTest(namespace=namespace, test=name):
                    self.assertEqual([_runs(item, PG, "test:conformance", name) for item in split].count(True),
                                     int(_runs(unsplit, PG, "test:conformance", name)))


if __name__ == "__main__":
    unittest.main()
