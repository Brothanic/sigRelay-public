"""Expiry metadata remains mandatory with cargo-deny's strict exception schema."""
import datetime
import os
import tempfile
import unittest
import helpers  # establishes the repository scripts import path
from lib import deps


class LicenceExpiry(unittest.TestCase):
    def check(self, comment, version="=0.17.14"):
        with tempfile.TemporaryDirectory() as directory:
            path = os.path.join(directory, "deny.toml")
            with open(path, "w") as handle:
                handle.write(comment + '\n[[licenses.exceptions]]\nname="ring"\nversion="' +
                             version + '"\nallow=["ISC"]\n')
            return deps.exception_expiry(path)[0]

    def test_exact_scoped_comment_accepts_and_version_change_rejects(self):
        note = "# license-exception ring@=0.17.14 TLS; expires " + str(datetime.date.today() + datetime.timedelta(days=7)) + "; SHA-384 " + "a" * 96
        self.assertFalse(self.check(note))
        self.assertTrue(self.check(note, "=0.17.15"))

    def test_missing_expired_and_duplicate_metadata_rejects(self):
        self.assertTrue(self.check(""))
        old = "# license-exception ring@=0.17.14 TLS; expires 2020-01-01; SHA-384 " + "a" * 96
        self.assertTrue(self.check(old))
        self.assertTrue(self.check(old + "\n" + old))

    def test_licence_text_hash_is_required(self):
        self.assertTrue(self.check("# license-exception ring@=0.17.14 expires " +
                                   str(datetime.date.today() + datetime.timedelta(days=7))))
