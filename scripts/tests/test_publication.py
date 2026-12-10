"""Publication scrub gate: verify detection and redact values from findings."""

from hashlib import sha256
import unittest

import helpers
from lib import publication, sources


class PublicationTests(unittest.TestCase):
    def test_recognizes_private_values_but_keeps_loopback_and_placeholders(self):
        for octets in ((10, 0, 0, 1), (172, 31, 0, 1), (192, 168, 0, 1), (100, 127, 0, 1)):
            address = ".".join(map(str, octets)).encode()
            self.assertEqual(publication.matches(b"http://" + address + b":3000."), ["private IPv4"])
        self.assertEqual(publication.matches(b"http://127.0.0.1:3000 relay.example.invalid"), [])
        self.assertEqual(publication.matches(b"$HOME/sdk 100.128.0.1 100.64.0.256"), [])
        self.assertEqual(publication.matches(b"file:///" + b"Users" + b"/tester/sdk"), ["home path"])
        self.assertEqual(publication.matches(b"/" + b"home" + b"/tester/sdk"), ["home path"])
        self.assertEqual(publication.matches(b"lifecycle/" + b"home/locked"), [])
        self.assertEqual(publication.matches(b"C:" + rb"\Users" + rb"\tester\sdk"), ["home path"])

    def test_checks_serial_digest_without_storing_a_literal(self):
        fixture = b"TESTSERIAL1"
        digest = sha256(fixture).hexdigest()
        self.assertEqual(publication.matches(b"adb -s " + fixture.lower(), serial_sha256=digest),
                         ["device serial"])
        self.assertEqual(publication.matches(b"TESTSERIAL2", serial_sha256=digest), [])
        self.assertEqual(publication.matches(fixture), [])

    def test_recognizes_syncthing_device_ids(self):
        for groups in (7, 8):
            fixture = b"-".join([b"ABCDE23"] * groups)
            self.assertEqual(publication.matches(fixture), ["Syncthing device ID"])
        self.assertEqual(publication.matches(b"<syncthing-device-id>"), [])

    def test_recognizes_bare_and_labeled_discord_snowflakes(self):
        long_id = b"1" * 19
        short_id = b"2" * 17
        for data in (long_id, b"Discord" + long_id, b"Discord message ID: " + short_id):
            self.assertEqual(publication.matches(data), ["Discord snowflake ID"])
        self.assertEqual(publication.matches(short_id), [])
        self.assertEqual(publication.matches(b"owner instruction (internal record)"), [])

    def test_reads_index_and_reports_only_path_and_category(self):
        root = helpers.scratch_repo(self)
        helpers.write(root, "public.md", "http://" + ".".join(map(str, (10, 0, 0, 1))))
        helpers.git(root, "add", "public.md")
        helpers.write(root, "public.md", "relay.example.invalid")
        result = publication.check(sources.Source("index", root))
        self.assertEqual(result.status, "fail")
        self.assertEqual(result.details["findings"], [{"path": "public.md", "rule": "private IPv4"}])
        self.assertEqual(publication.check(sources.Source("tree", root)).status, "pass")

    def test_does_not_read_environment_files(self):
        # A staged environment file is handled by path policy without opening it.
        class Fixture:
            def paths(self):
                return [".env.local", "public.md"]

            def read_many(self, paths):
                if paths != ["public.md"]:
                    raise AssertionError("unexpected path handed to blob reader")
                yield "public.md", b"public"

        self.assertEqual(publication.check(Fixture()).status, "pass")
