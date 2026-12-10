"""META042 C7b: crash evidence, attribution ranges, expectations and the planted crash cases on synthetic fixtures."""
import json
import pathlib
import tempfile
import unittest
from unittest import mock

import crashcap
from binding import expectation
from crash import CrashState, Image
from oracle import compare
from test_oracle import page

PATH = 'base/5/1259'
INVENTORY = {PATH: ('catalog', None)}
PAIR = {'pair': 'p1', 'endpoints': ['/x/a', '/x/b'], 'generation': 1}
MARKS = [['block.start', 3, 70, 1500], ['block.end', 3, 70, 2500], ['data_freeze.start', 3, None, 2600],
         ['data_freeze.end', 3, None, 2700], ['block.start', 4, 80, 3000]]


def capture(twin, redo=1000, end=5000, images=(), **binding):
    record = {'pair': 'p1', 'twin': twin, 'endpoint': '/x/' + twin, 'point': 'move.after_T1', 'generation': 1,
              'cut': 7, 'crashed': True, 'complete': True, 'redo': redo, 'end': end, 'images': list(images),
              'marks': MARKS, 'interrupted': [4, 80], 'interrupted_covered': True, 'last_record': end - 100,
              'timeline': 1, 'segment': 16 << 20}
    record.update(binding)
    return record


def recovery_of(record, **change):
    """The recovery binding `binding.py recovery` writes beside a capture after the twin's restart."""
    bound = {k: record[k] for k in crashcap.BINDING}
    bound.update({'recovered': True, 'end': record['end'], 'last_record': record['last_record'],
                  'first_after_recovery': record['end']})
    bound.update(change)
    return bound


def image_line(block=0, lsn=3100, apply=True, hole=(28, 7000)):
    return {'image': True, 'lsn': lsn, 'tablespace': 1663, 'database': 5, 'node': 1259, 'fork': 0,
            'block': block, 'apply': apply, 'hole_offset': hole[0], 'hole_length': hole[1], 'bimg_info': 3}


class Evidence(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self.tmp.name)

    def tearDown(self):
        self.tmp.cleanup()

    def claim(self, a, b, recovered=(None, None), **entry):
        """A claim over captures `a` and `b`, each in its own directory with its recovery binding (`recovered`
        overrides a twin's binding; False omits it)."""
        paths = []
        self.n = getattr(self, 'n', 0) + 1
        for twin, record, bound in (('a', a, recovered[0]), ('b', b, recovered[1])):
            folder = self.root / ('capture-%d-%s' % (self.n, twin))
            folder.mkdir()
            path = folder / 'capture.json'
            if record is not None:
                path.write_text(json.dumps(record))
                if bound is not False:
                    (folder / 'recovery.json').write_text(json.dumps(recovery_of(record) if bound is None else bound))
            paths.append(str(path))
        generation = {'generation': 1, 'point': 'move.after_T1', 'cut': 7, 'captures': paths,
                      'endpoints': ['/x/a', '/x/b'], 'marks_a': MARKS, 'marks_b': MARKS}
        generation.update(entry)
        return {'pair': 'p1', 'generations': [generation]}

    def test_bound_captures_give_a_ready_state_images_and_mark_ranges(self):
        state, images, spans, _ = crashcap.evidence(self.claim(capture('a', images=[image_line()]),
                                                               capture('b', redo=1100)), PAIR)
        self.assertTrue(state.ready)
        self.assertEqual(state.redo_lsn, (1000, 1100))
        self.assertEqual(images, [Image('a', PATH, 'main', 0, 3100, True, 28, 7000)])
        a = [(s, e, n) for t, s, e, n in spans if t == 'a']
        self.assertEqual([(s, e) for s, e, _ in a], [(1000, 1500), (1500, 2500), (2500, 2600), (2600, 2700),
                                                     (2700, 3000), (3000, 5001)])
        # The interrupted block (start mark, no end) owns the tail, keyed by attempt and position.
        self.assertIn('attempt 4 block at 80', a[-1][2])
        self.assertIn('attempt 3 data freezes', a[3][2])
        self.assertTrue(all(sum(1 for t, s, e, _ in spans if t == tw and s <= lsn < e) == 1
                            for tw in 'ab' for lsn in (1100, 2550, 3100, 5000)))

    def test_recurring_block_indices_of_two_attempts_stay_distinct(self):
        marks = [['block.start', 1, 70, 1500], ['block.end', 1, 70, 1600], ['block.start', 2, 70, 1700]]
        spans = crashcap.ranges(capture('a'), marks, 'a')
        self.assertEqual([n for *_, n in spans][1:], ['attempt 1 block at 70',
                                                     'after attempt 1 block at 70 (serving, burns)',
                                                     'attempt 2 block at 70'])

    def test_missing_foreign_incomplete_or_rebound_captures_refuse(self):
        good = capture('a')
        for claim, binding in ((None, PAIR), ({'captures': []}, PAIR),
                               (self.claim(good, None), PAIR),
                               (self.claim(good, capture('b', complete=False)), PAIR),
                               (self.claim(good, capture('b', crashed=False)), PAIR),
                               (self.claim(good, capture('b', pair='other')), PAIR),
                               (self.claim(good, capture('b', endpoint='/x/a')), PAIR),
                               (self.claim(good, capture('b', generation=2)), PAIR),
                               (self.claim(good, capture('b', cut=8)), PAIR),
                               (self.claim(good, capture('b')), dict(PAIR, pair='p2')),
                               (self.claim(good, capture('b')), dict(PAIR, endpoints=['/y/a', '/y/b'])),
                               (self.claim(good, capture('b')), dict(PAIR, generation=2)),
                               (self.claim(good, capture('b')), dict(PAIR, generation=0))):
            with self.assertRaises(crashcap.CrashRefused):
                crashcap.evidence(claim, binding)

    def test_each_capture_needs_its_matching_recovery_binding(self):
        """ASTRA-01: a capture's end is honoured only with PostgreSQL's recovery of that twin resuming exactly there."""
        a, b = capture('a'), capture('b')
        crashcap.evidence(self.claim(a, b), PAIR)
        for recovered in ((False, None), (None, False), (None, recovery_of(b, recovered=False)),
                          (None, recovery_of(b, end=4999)), (None, recovery_of(b, last_record=4800)),
                          (recovery_of(b), None), (None, recovery_of(b, generation=2)),
                          (None, recovery_of(b, cut=8))):
            with self.subTest(recovered=recovered), self.assertRaises(crashcap.CrashRefused):
                crashcap.evidence(self.claim(a, b, recovered=recovered), PAIR)

    def test_the_interrupted_block_is_bound_at_the_hook_and_must_own_decoded_wal(self):
        """ASTRA-03: the requested block needs its start mark as the last mark inside the decoded WAL; it covers
        decoded WAL only when that start lies before the decoded end."""
        self.assertEqual(crashcap.interrupted_block(None, MARKS, 5000), (None, None))
        self.assertEqual(crashcap.interrupted_block([4, 80], MARKS, 5000), ([4, 80], True))
        # The start mark beyond (or at) the decoded end: requested, but it owns no decoded WAL.
        self.assertEqual(crashcap.interrupted_block([4, 80], MARKS, 3000), ([4, 80], False))
        self.assertEqual(crashcap.interrupted_block([4, 80], MARKS, 2800), ([4, 80], False))
        for requested, end in (([4, 81], 5000), ([5, 80], 5000), ([3, 70], 5000)):
            with self.subTest(requested=requested), self.assertRaises(crashcap.CrashRefused):
                # No start mark at all, or an earlier block followed by other marks inside the decoded WAL.
                crashcap.interrupted_block(requested, MARKS, end)

    def test_marks_are_the_captures_own(self):
        """ASTRA-03: a claim cannot substitute other marks for the ones bound into the capture."""
        other = [['block.start', 9, 90, 1500], ['block.start', 9, 91, 3000]]
        with self.assertRaises(crashcap.CrashRefused):
            crashcap.evidence(self.claim(capture('a'), capture('b'), marks_b=other), PAIR)
        crashcap.evidence(self.claim(capture('a'), capture('b'), marks_a=None, marks_b=None), PAIR)

    def test_marks_out_of_order_refuse_and_are_never_sorted(self):
        with self.assertRaises(crashcap.CrashRefused):
            crashcap.ranges(capture('a'), [MARKS[1], MARKS[0]], 'a')
        with self.assertRaises(crashcap.CrashRefused):
            crashcap.checked_marks([['block.start', 1, 2, 30], ['block.end', 1, 2, 20]])

    def test_marks_must_cover_the_capture(self):
        with self.assertRaises(crashcap.CrashRefused):
            crashcap.ranges(capture('a', end=1200), MARKS, 'a')
        # Marks past the decoded end (WAL inserted but never written before the stop) partition nothing.
        spans = crashcap.ranges(capture('a', end=2550), MARKS, 'a')
        self.assertEqual(spans[-1][1:3], (2500, 2551))
        with self.assertRaises(crashcap.CrashRefused):
            crashcap.ranges(capture('a'), [['unknown', 1, None, 1500]], 'a')


class RecoveryBinding(unittest.TestCase):
    """TWIN-BINDING-RECYCLE: the recovery binding keeps the helper's diagnostic refusal and records where it read."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self.tmp.name)
        record = capture('a', end=4096, missing_contrecord=16 << 20)
        self.path = self.root / 'capture.json'
        self.path.write_text(json.dumps(record))
        self.manifest = {'capture': str(self.path), 'endpoint': '/x/a', 'work': str(self.root)}

    def tearDown(self):
        self.tmp.cleanup()

    def bind(self, returncode, stdout=b'', stderr=b''):
        done = crashcap.subprocess.CompletedProcess([], returncode, stdout, stderr)
        with mock.patch.object(crashcap, 'build_capture', return_value=self.root / 'wal_capture'), \
                mock.patch.object(crashcap.subprocess, 'run', return_value=done) as run:
            result = crashcap.recovery(self.manifest)
        return result, run.call_args[0][0]

    def test_a_segment_refusal_keeps_its_phase_segment_page_and_errno(self):
        label = ('capture segment missing inside the retained range or unreadable: phase continuation, segment '
                 '000000010000000000000032, highest scanned 000000010000000000000033, page 0/32FFF000, errno 2 '
                 '(No such file or directory)')
        with self.assertRaises(crashcap.CrashRefused) as caught:
            self.bind(1, stderr=b'wal_capture: error: ' + label.encode() + b'\n')
        self.assertEqual(str(caught.exception), 'recovery binding refused: ' + label)

    def test_the_bound_record_names_where_the_reader_started(self):
        out = {'continuation': True, 'at': (16 << 20) + 120, 'prev': (16 << 20) + 40, 'overwrite': (16 << 20) + 40,
               'read_from': 16 << 20, 'end_of_recovery_checkpoint': True}
        result, argv = self.bind(0, stdout=json.dumps(out).encode() + b'\n')
        self.assertEqual(argv[1:], ['--continuation', '/x/a/data/pg_wal', '1', str(16 << 20), '4096', '3996',
                                    str(16 << 20)])
        self.assertEqual((result['read_from'], result['overwrite_contrecord'], result['first_after_recovery']),
                         (16 << 20, (16 << 20) + 40, (16 << 20) + 120))


class Expectation(unittest.TestCase):
    def test_named_failures_passes_and_difference_patterns(self):
        checks = {'comparison': False, 'raw_l_a': True, 'physical_b': True, 'crash_gate': None}
        diffs = [['pg_class', PATH, 3]]
        self.assertEqual(expectation({'fail': ['comparison'], 'ok': ['raw_l_a'], 'differences': [r'^pg_class\|']},
                                     checks, diffs, False), [])
        self.assertEqual(len(expectation({'fail': ['raw_l_a']}, checks, diffs, False)), 1)
        self.assertEqual(len(expectation({'ok': ['comparison']}, checks, diffs, False)), 1)
        self.assertEqual(len(expectation({'differences': [r'^pg_statistic\|']}, checks, diffs, False)), 1)
        # A check that did not apply (no crash claim) neither fails nor passes as stated; unknown names never pass.
        self.assertEqual(len(expectation({'ok': ['crash_gate']}, checks, diffs, False)), 1)
        self.assertEqual(len(expectation({'fail': ['crash_gate']}, checks, diffs, False)), 1)
        self.assertEqual(len(expectation({'fail': ['nonexistent']}, checks, diffs, False)), 1)
        self.assertEqual(len(expectation({'plants': True}, checks, diffs, False)), 1)

    def test_exact_physical_hits(self):
        checks = {'physical_b': False}
        stated = {'fail': ['physical_b'], 'physical_hits': [['expired', 'expired-0'], ['live', 'live-0']]}
        self.assertEqual(expectation(stated, checks, [], False, [['live', 'live-0'], ['expired', 'expired-0']]), [])
        # The wrong failure (a lost live control) or an extra due canary does not satisfy the stated hits.
        self.assertEqual(len(expectation(stated, checks, [], False, [['expired', 'expired-0']])), 1)
        self.assertEqual(len(expectation(stated, checks, [], False, [['expired', 'expired-0'], ['live', 'live-0'],
                                                                     ['aborted', 'aborted-0']])), 1)


class Planted(unittest.TestCase):
    """The planted cases on synthetic pages: equal pages with zero free space and an applicable image in A."""

    def setUp(self):
        self.state = CrashState(True, True, (90, 90))
        self.spans = [('a', 90, 1000, 'block'), ('b', 90, 1000, 'block')]
        self.images = [Image('a', PATH, 'main', 0, 100, True, 28, 7000)]

    def run_compare(self, fa, fb, images):
        return compare(fa, fb, INVENTORY, INVENTORY, {}, crash=self.state, images=images, ranges=self.spans,
                       page_types={PATH: 'heap'})

    def pages(self, n=2):
        data = bytes(page()) * n
        return {PATH: data}, {PATH: data}

    def test_each_case_is_judged_on_its_exact_block_with_a_clean_control(self):
        # Block 0 has A's image (defect 13, R4-S1); block 1 has no image (defect 15).
        a, b = self.pages()
        cases, ok = crashcap.planted(a, b, [PATH], {PATH: 'heap'}, self.state, self.images, self.spans,
                                     self.run_compare)
        self.assertTrue(ok, cases)
        by = {c['case'].split(' ')[0] + ' ' + c['case'].split(' ')[1]: c for c in cases}
        self.assertEqual(by['defect13 occupied']['refused'], [[PATH, 0]])
        self.assertEqual(by['defect15 free-space']['refused'], [[PATH, 1]])
        self.assertEqual(by['r4_s1 control:']['classified'], [[PATH, 'main', 0]])
        self.assertEqual(by['r4_s1 non-applicable']['refused'], [[PATH, 0]])
        self.assertEqual(by['r4_s1 zero-hole']['refused'], [[PATH, 0]])
        self.assertTrue(all(c['control_clean'] for c in cases))

    def test_the_verdict_must_match_as_well_as_the_diagnostic(self):
        """ASTRA-07: a comparison that names the right block but accepts it does not satisfy a refusal case."""
        a, b = self.pages()
        lenient = lambda fa, fb, images: dict(self.run_compare(fa, fb, images), comparison_accepted=True)
        cases, ok = crashcap.planted(a, b, [PATH], {PATH: 'heap'}, self.state, self.images, self.spans, lenient)
        self.assertFalse(ok)
        self.assertFalse(next(c for c in cases if c['case'].startswith('defect13'))['ok'])

    def test_an_unrelated_refusal_in_the_same_file_fails_every_case(self):
        a, b = self.pages(3)
        broken = bytearray(b[PATH])
        broken[2 * 8192 + 7840] ^= 1  # block 2 differs inside a tuple: the control is not clean
        cases, ok = crashcap.planted(a, {PATH: bytes(broken)}, [PATH], {PATH: 'heap'}, self.state, self.images,
                                     self.spans, self.run_compare)
        self.assertFalse(ok)
        self.assertTrue(all(not c['control_clean'] for c in cases if 'control_clean' in c))

    def test_a_sample_without_suitable_pages_is_not_counted_as_passing(self):
        a, b = self.pages(1)
        cases, ok = crashcap.planted(a, b, [PATH], {PATH: 'heap'}, self.state, [], self.spans, self.run_compare)
        self.assertFalse(ok)
        self.assertTrue(any('no suitable page' in c.get('note', '') for c in cases))


if __name__ == '__main__':
    unittest.main()
