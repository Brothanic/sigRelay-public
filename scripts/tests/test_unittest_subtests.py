"""Real unittest output regressions, including Python 3.9's statusless subtests."""

import sys
import unittest

import helpers
from lib import common, knownfail, testcheck, testsrun

MODULE = '''import unittest

class Cases(unittest.TestCase):
    def test_a_pass(self):
        """A description on a separate output line."""
        for value in (1, 2):
            with self.subTest(value=value):
                self.assertGreater(value, 0)

    def test_b_fail(self):
        for value in (0, 1, 2):
            with self.subTest(value=value):
                self.assertEqual(value, 0)

    def test_c_error(self):
        with self.subTest('fixture', operation='lookup'):
            raise ValueError('public fixture')

    def test_d_nested(self):
        with self.subTest(outer=1):
            with self.subTest(inner=2):
                self.fail('public fixture')

    def test_e_skip(self):
        with self.subTest(value=0):
            self.skipTest('public fixture')

    def test_f_pass(self):
        with self.subTest():
            pass
'''


class UnittestSubtestTests(unittest.TestCase):
    def setUp(self):
        self.root = helpers.tmpdir(self)
        helpers.write(self.root, 'test_fixture.py', MODULE)

    def run_fixture(self, names=()):
        code, out, err, _ = common.run(
            [sys.executable, '-m', 'unittest', '-v'] + list(names or ('test_fixture',)),
            cwd=self.root, timeout=30, merge_stderr=True,
            env={'PYTHONDONTWRITEBYTECODE': '1'})
        text = out.decode() + (err or b'').decode()
        return code, text, testsrun.parse_unittest(text, 'fixture')

    def test_real_failures_errors_nested_and_following_passes(self):
        code, text, (results, counts, problems) = self.run_fixture()
        self.assertEqual(code, 1)
        self.assertIn('Ran 6 tests', text)
        self.assertEqual(problems, [])
        prefix = 'fixture::test_fixture.Cases.'
        self.assertEqual(results, {
            prefix + 'test_a_pass': 'ok',
            prefix + 'test_b_fail (value=1)': 'failed',
            prefix + 'test_b_fail (value=2)': 'failed',
            prefix + "test_c_error [fixture] (operation='lookup')": 'failed',
            prefix + 'test_d_nested (inner=2, outer=1)': 'failed',
            prefix + 'test_e_skip': 'ignored',
            prefix + 'test_f_pass': 'ok',
        })
        self.assertEqual(counts, {'passed': 2, 'failed': 4, 'ignored': 1})
        self.assertEqual(sum(counts.values()), len(results))
        item = {'id': 'fixture', 'kind': 'python-unittest', 'timeout': 30}
        record = dict(results=results, exit_code=code, timed_out=False, harness_problems=problems)
        failures = {key for key, status in results.items() if status == 'failed'}
        self.assertEqual(testcheck.item_problems(item, record, failures), [])
        self.assertTrue(testcheck.item_problems(item, record, failures - {prefix + 'test_b_fail (value=2)'}))
        entries = [dict(test=key) for key in failures]
        unexpected, quarantined, not_run = knownfail.evaluate(entries, results)
        self.assertEqual(unexpected, [])
        self.assertEqual(set(quarantined), failures)
        self.assertEqual(not_run, [])

    def test_passing_subtests_count_once_per_method(self):
        code, _, (results, counts, problems) = self.run_fixture(
            ('test_fixture.Cases.test_a_pass', 'test_fixture.Cases.test_f_pass'))
        self.assertEqual(code, 0)
        self.assertEqual(problems, [])
        self.assertEqual(len(results), 2)
        self.assertEqual(counts, {'passed': 2, 'failed': 0, 'ignored': 0})

    def test_last_statusless_method_is_resolved_from_details(self):
        code, _, (results, counts, problems) = self.run_fixture(('test_fixture.Cases.test_b_fail',))
        self.assertEqual(code, 1)
        self.assertEqual(problems, [])
        self.assertEqual(len(results), 2)
        self.assertEqual(counts, {'passed': 0, 'failed': 2, 'ignored': 0})

    def test_python39_concatenated_headers_and_311_verbose_subtest_lines(self):
        for header in (
            'test_a (m.T) ... test_b (m.T) ... ok\n',
            'test_a (m.T.test_a) ... \n  test_a (m.T.test_a) (n=1) ... FAIL\n'
            '  test_a (m.T.test_a) (n=2) ... ERROR\ntest_b (m.T.test_b) ... ok\n',
        ):
            text = header + '\n' + '=' * 70 + '\nFAIL: test_a (m.T) (n=1)\n'
            text += '-' * 70 + '\npublic traceback\n' + '=' * 70 + '\nERROR: test_a (m.T) (n=2)\n'
            text += '-' * 70 + '\npublic traceback\n\n' + '-' * 70 + '\nRan 2 tests in 0.001s\nFAILED (failures=1, errors=1)\n'
            results, counts, problems = testsrun.parse_unittest(text, 'p')
            self.assertEqual(problems, [])
            self.assertEqual(results, {'p::m.T.test_a (n=1)': 'failed', 'p::m.T.test_a (n=2)': 'failed',
                                       'p::m.T.test_b': 'ok'})
            self.assertEqual(counts, {'passed': 1, 'failed': 2, 'ignored': 0})

    def test_missing_status_wrong_ran_and_duplicate_headers_fail_closed(self):
        samples = (
            ('test_a (m.T) ... \nRan 1 test in 0.001s\n', 'status missing'),
            ('test_a (m.T) ... ok\n' + '-' * 70 + '\nRan 2 tests in 0.001s\nOK\n', '2 tests but 1 method'),
            ('test_a (m.T) ... ok\ntest_a (m.T) ... ok\n' + '-' * 70 + '\nRan 2 tests in 0.001s\nOK\n', 'duplicate'),
            ('test_a (m.T) ... ok\n', "no 'Ran N tests'"),
        )
        for text, expected in samples:
            problems = testsrun.parse_unittest(text, 'p')[2]
            self.assertTrue(any(expected in p for p in problems), problems)

    def test_test_output_cannot_supply_extra_result_footers(self):
        for printed in ('OK', 'FAILED (errors=99)', 'Ran 99 tests in 1s'):
            text = ('test_a (m.T) ... public output\n' + printed +
                    '\nok\n\n' + '-' * 70 + '\nRan 1 test in 0.001s\n\nOK\n')
            results, counts, problems = testsrun.parse_unittest(text, 'p')
            self.assertEqual(problems, [])
            self.assertEqual(results, {'p::m.T.test_a': 'ok'})
            self.assertEqual(counts['passed'], 1)

    def test_real_buffered_stdout_after_result_block_is_not_a_footer(self):
        helpers.write(self.root, 'test_printing.py', """import unittest
class Printing(unittest.TestCase):
    def test_print(self):
        print('OK')
        print('FAILED (errors=99)')
        print('Ran 99 tests in 1s')
""")
        code, _, (results, counts, problems) = self.run_fixture(('test_printing',))
        self.assertEqual(code, 0)
        self.assertEqual(problems, [])
        self.assertEqual(counts, {'passed': 1, 'failed': 0, 'ignored': 0})

    def test_missing_final_block_never_accepts_printed_footer(self):
        header = 'test_a (m.T) ... output\nRan 1 test in 1s\nOK\nok\n'
        for tail in ('', '\nRan 1 test in 0.001s\n', '\nOK\n',
                     '\nRan 1 test in 0.001s\nFAILED (errors='):
            self.assertTrue(testsrun.parse_unittest(header + tail, 'p')[2])

    def test_truncated_last_block_cannot_fall_back_to_an_earlier_block(self):
        text = ('test_a (m.T) ... output\n' + '-' * 70 +
                '\nRan 1 test in 1s\nOK\nok\n' + '-' * 70 +
                '\nRan 1 test in 0.001s\n')
        self.assertTrue(testsrun.parse_unittest(text, 'p')[2])

    def test_missing_subtest_detail_cannot_be_hidden_by_quarantine(self):
        _, text, _ = self.run_fixture(('test_fixture.Cases.test_b_fail',))
        # Remove exactly one complete detail block, leaving Ran and the footer.
        blocks = text.split('=' * 70)
        self.assertEqual(len(blocks), 3)
        damaged = blocks[0] + '=' * 70 + blocks[1]
        footer = blocks[2][blocks[2].index('-' * 70 + '\nRan '):]
        damaged += footer
        results, _, problems = testsrun.parse_unittest(damaged, 'fixture')
        self.assertTrue(any('footer reports 2 failures/errors but 1' in p for p in problems), problems)
        item = {'id': 'fixture', 'kind': 'python-unittest', 'timeout': 30}
        record = dict(results=results, exit_code=1, timed_out=False, harness_problems=problems)
        self.assertTrue(testcheck.item_problems(item, record, set(results)))

    def test_interleaved_warning_status_and_ordinary_failure_keep_identity(self):
        text = ('test_a (m.T) ... public warning\nmore warning\nok\n'
                'test_b (m.T)\na description ... FAIL\n\n' + '=' * 70 + '\nFAIL: test_b (m.T)\n' +
                '-' * 70 + '\ntest_fake (m.T) ... ok\n\n' + '-' * 70 + '\nRan 2 tests in 0.001s\nFAILED (failures=1)\n')
        results, counts, problems = testsrun.parse_unittest(text, 'p')
        self.assertEqual(problems, [])
        self.assertEqual(results, {'p::m.T.test_a': 'ok', 'p::m.T.test_b': 'failed'})
        self.assertEqual(counts, {'passed': 1, 'failed': 1, 'ignored': 0})


    def test_real_expected_failure_is_distinct_from_a_passing_test(self):
        import io

        class Outcomes(unittest.TestCase):
            def test_passes(self):
                self.assertTrue(True)

            @unittest.expectedFailure
            def test_expected(self):
                self.fail("expected assertion failure")

            @unittest.skip("fixture unavailable")
            def test_skipped(self):
                pass

        stream = io.StringIO()
        Outcomes.__qualname__ = "Outcomes"
        suite = unittest.defaultTestLoader.loadTestsFromTestCase(Outcomes)
        unittest.TextTestRunner(stream=stream, verbosity=2).run(suite)
        results, counts, problems = testsrun.parse_unittest(stream.getvalue(), "fixture")
        self.assertEqual(problems, [])
        self.assertEqual(set(results.values()), {"ok", "ignored", "expected_failure"})
        self.assertEqual(counts, {"passed": 1, "failed": 0, "ignored": 1, "expected_failures": 1})


RULE = '-' * 70 + '\n'
PASSED = 'test_a (m.T) ... ok\n'
SKIPPED = "test_b (m.T) ... skipped 'public fixture'\n"
EXPECTED = 'test_c (m.T) ... expected failure\n'
FAILED = 'test_d (m.T) ... FAIL\n'
DETAIL = '\n' + '=' * 70 + '\nFAIL: test_d (m.T)\n' + RULE + 'public traceback\n'
SKIP_COUNT = 'unittest footer skipped count does not match parsed outcomes'
EXPECTED_COUNT = 'unittest footer expected failures count does not match parsed outcomes'
VERDICT = 'unittest footer verdict contradicts parsed outcomes'


def output(methods, footer, details=''):
    text = methods + details
    return text + '\n' + RULE + 'Ran %d tests in 0.001s\n\n%s\n' % (methods.count(' ... '), footer)


class UnittestFooterTests(unittest.TestCase):
    """GATES-FIX-1 DR-13 (catalog G03): the footer has to agree with the named outcomes."""

    def problems(self, methods, footer, details=''):
        return testsrun.parse_unittest(output(methods, footer, details), 'p')[2]

    def test_agreeing_footers_are_accepted(self):
        for methods, footer, details, outcomes in (
                (PASSED, 'OK', '', ['ok']),
                (PASSED + SKIPPED, 'OK (skipped=1)', '', ['ignored', 'ok']),
                (PASSED + EXPECTED, 'OK (expected failures=1)', '', ['expected_failure', 'ok']),
                (PASSED + SKIPPED + EXPECTED, 'OK (skipped=1, expected failures=1)', '',
                 ['expected_failure', 'ignored', 'ok']),
                (PASSED + SKIPPED + EXPECTED + FAILED, 'FAILED (failures=1, skipped=1, expected failures=1)', DETAIL,
                 ['expected_failure', 'failed', 'ignored', 'ok'])):
            with self.subTest(footer=footer):
                results, counts, problems = testsrun.parse_unittest(output(methods, footer, details), 'p')
                self.assertEqual(problems, [])
                self.assertEqual(sorted(results.values()), outcomes)
                self.assertEqual(counts, dict(
                    {'passed': 1, 'failed': outcomes.count('failed'), 'ignored': outcomes.count('ignored')},
                    **({'expected_failures': 1} if 'expected_failure' in outcomes else {})))

    def test_skip_count_mismatch_is_refused(self):
        for methods, footer in ((PASSED, 'OK (skipped=1)'), (PASSED + SKIPPED, 'OK'),
                                (PASSED + SKIPPED, 'OK (skipped=0)'), (PASSED + SKIPPED, 'OK (skipped=2)')):
            with self.subTest(methods=methods, footer=footer):
                self.assertEqual(self.problems(methods, footer), [SKIP_COUNT])

    def test_expected_failure_count_mismatch_is_refused(self):
        for methods, footer in ((PASSED, 'OK (expected failures=1)'), (PASSED + EXPECTED, 'OK'),
                                (PASSED + EXPECTED, 'OK (expected failures=0)'),
                                (PASSED + EXPECTED, 'OK (expected failures=2)')):
            with self.subTest(methods=methods, footer=footer):
                self.assertEqual(self.problems(methods, footer), [EXPECTED_COUNT])

    def test_skips_and_expected_failures_cannot_stand_in_for_each_other(self):
        for methods, footer in ((PASSED + SKIPPED, 'OK (expected failures=1)'), (PASSED + EXPECTED, 'OK (skipped=1)'),
                                (PASSED + SKIPPED + EXPECTED, 'OK (skipped=2)'),
                                (PASSED + SKIPPED + EXPECTED, 'OK (expected failures=2)')):
            with self.subTest(methods=methods, footer=footer):
                self.assertEqual(self.problems(methods, footer), [SKIP_COUNT, EXPECTED_COUNT])

    def test_mismatch_beside_a_failure_is_refused(self):
        for footer, problem in (('FAILED (failures=1)', SKIP_COUNT), ('FAILED (failures=1, skipped=2)', SKIP_COUNT)):
            with self.subTest(footer=footer):
                self.assertEqual(self.problems(PASSED + SKIPPED + FAILED, footer, DETAIL), [problem])

    def test_verdict_that_contradicts_the_outcomes_is_refused(self):
        for methods, footer, details in ((PASSED + SKIPPED, 'FAILED (skipped=1)', ''),
                                         (PASSED + EXPECTED, 'FAILED (expected failures=1)', ''),
                                         (PASSED + FAILED, 'OK (failures=1)', DETAIL)):
            with self.subTest(footer=footer):
                self.assertEqual(self.problems(methods, footer, details), [VERDICT])

    def test_an_unexpected_success_is_a_failure_and_not_an_expected_one(self):
        unexpected = 'test_c (m.T) ... unexpected success\n'
        results, counts, problems = testsrun.parse_unittest(
            output(PASSED + unexpected, 'FAILED (unexpected successes=1)'), 'p')
        self.assertEqual((results['p::m.T.test_c'], counts['failed'], problems), ('failed', 1, []))
        self.assertTrue(self.problems(PASSED + unexpected, 'OK (expected failures=1)'))
        self.assertTrue(self.problems(PASSED + EXPECTED, 'FAILED (unexpected successes=1)'))

    def test_printed_status_text_cannot_turn_an_expected_failure_into_a_pass(self):
        printed = 'test_c (m.T) ... ok\nexpected failure\n'
        self.assertEqual(self.problems(PASSED + printed, 'OK (expected failures=1)'), [EXPECTED_COUNT])
        self.assertEqual(self.problems(PASSED + 'test_c (m.T) ... public output\nexpected failure\n',
                                       'OK (expected failures=1)'), [])


class UnittestOpenDefectTests(unittest.TestCase):
    """Red on GATES-FIX-1. Land with the parser fix."""

    def test_repeated_or_unknown_footer_fields_are_refused(self):
        for methods, footer in ((PASSED + SKIPPED, 'OK (skipped=5, skipped=1)'), (PASSED, 'OK (bogus=3)'),
                                (PASSED, 'OK (nothing)')):
            with self.subTest(footer=footer):
                self.assertTrue(testsrun.parse_unittest(output(methods, footer), 'p')[2])

    def test_real_skips_in_several_subtests_are_accepted(self):
        """Python counts each skipped subtest in the footer, so genuine output is refused."""
        import io

        class Skips(unittest.TestCase):
            def test_pass(self):
                pass

            def test_two_skips(self):
                for value in (1, 2):
                    with self.subTest(value=value):
                        self.skipTest('public fixture')

            def test_skip_and_fail(self):
                with self.subTest(value=1):
                    self.skipTest('public fixture')
                with self.subTest(value=2):
                    self.fail('public fixture')

        Skips.__qualname__ = 'Skips'
        for name in ('test_two_skips', 'test_skip_and_fail'):
            with self.subTest(name=name):
                stream = io.StringIO()
                unittest.TextTestRunner(stream=stream, verbosity=2).run(
                    unittest.TestSuite([Skips('test_pass'), Skips(name)]))
                self.assertEqual(testsrun.parse_unittest(stream.getvalue(), 'p')[2], [])


class UnittestPassRequiredTests(unittest.TestCase):
    """GATES-FIX-1 DR-13 (catalog G03): only a passing outcome establishes an executed test."""

    REQUIRED_ID = 'network-build-boundaries::test_network.NetworkBuilds.test_independent_fixture'
    ITEM = {'id': 'network-build-boundaries', 'kind': 'python-unittest', 'start': 'scripts/network_checks', 'timeout': 30}

    def item_problems(self, methods, footer, item=None):
        item = item or {'id': 'p', 'kind': 'python-unittest', 'timeout': 30}
        results, _, problems = testsrun.parse(item, output(methods, footer))
        self.assertEqual(problems, [])
        record = dict(results=results, exit_code=0, timed_out=False, harness_problems=problems)
        return testcheck.item_problems(item, record, set())

    def test_an_item_without_a_passing_test_is_refused(self):
        for methods, footer in ((SKIPPED, 'OK (skipped=1)'), (EXPECTED, 'OK (expected failures=1)'),
                                (SKIPPED + EXPECTED, 'OK (skipped=1, expected failures=1)')):
            with self.subTest(footer=footer):
                self.assertEqual(self.item_problems(methods, footer), ['p: no tests passed'])
                self.assertEqual(self.item_problems(PASSED + methods, footer), [])

    def test_a_required_identity_has_to_pass(self):
        name = 'test_independent_fixture (test_network.NetworkBuilds) ... '
        prefix = 'network-build-boundaries: required check %s ' % self.REQUIRED_ID
        self.assertIn(self.REQUIRED_ID, testcheck.REQUIRED['network-build-boundaries'][1])
        self.assertEqual(self.item_problems(PASSED + name + 'ok\n', 'OK', self.ITEM), [])
        for status, footer, words in (('expected failure', 'OK (expected failures=1)', 'had an expected failure'),
                                      ("skipped 'public fixture'", 'OK (skipped=1)', 'was skipped')):
            with self.subTest(status=status):
                self.assertEqual(self.item_problems(PASSED + name + status + '\n', footer, self.ITEM), [prefix + words])
        # A passing neighbour with a similar name is a different identity.
        for neighbour in ('test_independent_fixture (test_network.Other) ... ok\n',
                          'test_independent_fixture_2 (test_network.NetworkBuilds) ... ok\n'):
            with self.subTest(neighbour=neighbour):
                self.assertEqual(self.item_problems(neighbour, 'OK', self.ITEM), [prefix + 'did not run'])


if __name__ == '__main__':
    unittest.main()
