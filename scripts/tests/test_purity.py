"""Exercise the production dependency ban with real offline Cargo metadata."""

import json
import os
import unittest
from unittest import mock

from helpers import have, tmpdir, write
from lib import common, purity


@unittest.skipUnless(have("cargo"), "cargo required")
class PureDependencyTests(unittest.TestCase):
    def setUp(self):
        self.root = tmpdir(self)
        write(self.root, "core/Cargo.toml", '[workspace]\nmembers=["wire", "protocol", "impure"]\nresolver="2"\n')
        for folder, name in (("wire", "sigrelay-wire"), ("protocol", "sigrelay-protocol"), ("impure", "sha2")):
            write(self.root, "core/%s/Cargo.toml" % folder,
                  '[package]\nname="%s"\nversion="0.1.0"\nedition="2021"\n' % name)
            write(self.root, "core/%s/src/lib.rs" % folder, "#![forbid(unsafe_code)]\n")
        self.wire = os.path.join(self.root, "core/wire/Cargo.toml")
        self.protocol = os.path.join(self.root, "core/protocol/Cargo.toml")
        self.append(self.protocol, '[dependencies]\nsigrelay-wire={path="../wire"}\n')

    @staticmethod
    def append(path, text):
        with open(path, "a", encoding="utf-8") as handle:
            handle.write(text)

    def check(self):
        with mock.patch.object(common, "ROOT", self.root):
            return purity.check()

    def test_closed_pure_graph_and_dev_only_dependency_pass(self):
        self.assertEqual(self.check().status, "pass")
        self.append(self.wire, '[dev-dependencies]\nsha2={path="../impure"}\n')
        self.assertEqual(self.check().status, "pass")

    def test_crypto_dependency_fails_in_either_pure_crate_even_if_renamed(self):
        for path, name in ((self.wire, "sigrelay-wire"), (self.protocol, "sigrelay-protocol")):
            with self.subTest(crate=name):
                # Re-open a separate dependency table for wire; protocol already has one.
                self.append(path, ('[dependencies]\n' if path == self.wire else '') +
                            'disguised={package="sha2",path="../impure"}\n')
                result = self.check()
                self.assertEqual(result.status, "fail")
                self.assertIn(name + ": banned normal dependency sha2", result.details["problems"])

    def test_build_optional_and_nonhost_io_dependencies_fail(self):
        for table, extra in (("build-dependencies", ""), ("dependencies", ",optional=true"),
                             ('target.\'cfg(target_os = "none")\'.dependencies', "")):
            with self.subTest(table=table):
                # Reuse the fake package with an IO name to show this is an allowlist,
                # rather than a list limited to currently selected crypto libraries.
                write(self.root, "core/impure/Cargo.toml",
                      '[package]\nname="tokio"\nversion="0.1.0"\nedition="2021"\n')
                write(self.root, "core/wire/Cargo.toml",
                      '[package]\nname="sigrelay-wire"\nversion="0.1.0"\nedition="2021"\n' +
                      '[%s]\ntokio={path="../impure"%s}\n' % (table, extra))
                result = self.check()
                self.assertEqual(result.status, "fail")
                kind = "build" if table == "build-dependencies" else "normal"
                self.assertIn("sigrelay-wire: banned %s dependency tokio" % kind,
                              result.details["problems"])

    def test_missing_pure_crate_or_invalid_metadata_fails_closed(self):
        with mock.patch.object(common, "run", return_value=(0, b'{}', b'', 0)):
            self.assertEqual(self.check().status, "fail")
        with mock.patch.object(common, "run", return_value=(127, b'', b'', 0)):
            self.assertEqual(self.check().status, "fail")
        with mock.patch.object(common, "run", return_value=(0, b'{"workspace_members":[],"packages":[]}', b'', 0)):
            self.assertEqual(self.check().status, "fail")

    def test_allowed_package_name_cannot_hide_an_external_wire(self):
        workspace = os.path.join(self.root, "core")
        code, out, _, _ = common.run(["cargo", "metadata", "--offline", "--no-deps", "--format-version", "1"],
                                     cwd=workspace, timeout=60)
        self.assertEqual(code, 0)
        data = json.loads(out)
        protocol = next(p for p in data["packages"] if p["name"] == "sigrelay-protocol")
        protocol["dependencies"][0]["path"] = os.path.join(self.root, "elsewhere")
        self.assertTrue(purity.validate(data, workspace))

    def test_no_core_workspace_does_not_require_cargo(self):
        with mock.patch.object(purity.deps, "cargo_workspaces", return_value=[]), \
                mock.patch.object(common, "run", side_effect=AssertionError("must not run")):
            self.assertEqual(self.check().status, "pass")
