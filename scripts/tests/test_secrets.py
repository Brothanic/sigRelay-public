"""The gitleaks allowlist stays exact (G-4, R-1): synthetic values (made at run time, never
committed, never printed) are caught in new files and in every exempt file, in tree,
staged and outgoing modes, including fresh random values of every value shape round 1
admitted. Allowlists list exact escaped values only; files with more values are pinned
whole. Ignored files are never scanned (M-2); pinned files clear only with their exact
bytes."""

import hashlib
import json
import os
import random
import re
import shutil
import string
import unittest
from unittest import mock

import helpers
from lib import checkrun, secrets

REVIEWED_VALUE = "scripts/tests/fixtures/reviewed-value.txt"
PINNED_MANIFEST = "test-vectors/conformance/ed25519_parity/PROVENANCE.json"
SEED = "core/third_party/ml-dsa-0.1.1-sigrelay.2/source/tests/examples/ML-DSA-44-seed.priv"


def pem(body):
    """A synthetic private-key block; the markers are split so this file is not itself a finding."""
    return "-----BEGIN " + "PRIVATE KEY-----\n%s\n-----END " % body + "PRIVATE KEY-----\n"


def synthetic_token(length=40):
    """Letters and digits alternate, so the token never contains a gitleaks stopword; a fully
    random token was missed about 1 time in 200 (manager measurement 2026-11-09)."""
    rng = random.SystemRandom()
    while True:
        token = "".join(rng.choice(string.ascii_letters if i % 2 == 0 else string.digits) for i in range(length))
        if any(c.isupper() for c in token):
            return token


BEDROCK_DEFINITION = "exact public detection marker in the upstream Bedrock rule definition"


def allowlist_blocks():
    """[(description, [exact paths], [value regexes])] for every [[allowlists]] entry of .gitleaks.toml."""
    text = helpers.read(os.path.join(helpers.REPO, ".gitleaks.toml"))
    out = []
    for block in text.split("[[allowlists]]")[1:]:
        desc = re.search(r'description = "([^"]+)"', block).group(1)
        regexes, paths = block.split("regexes = [", 1)[1].split("paths = [", 1)
        patterns = re.findall(r"'''(.+?)'''", paths)
        if not patterns or not all(is_anchored_literal(rx) for rx in patterns):
            raise AssertionError("every project allowlist path must be an anchored literal")
        out.append((desc, [re.sub(r"\\(.)", r"\1", p[1:-1]) for p in patterns],
                    re.findall(r"'''(.+?)'''", regexes)))
    return out


def is_anchored_literal(rx):
    """^...$ where every regex metacharacter is escaped and no escape is a class (\\d, \\w...)."""
    if not (rx.startswith("^") and rx.endswith("$")) or len(rx) < 3:
        return False
    body, i = rx[1:-1], 0
    while i < len(body):
        if body[i] == "\\":
            if i + 1 >= len(body) or body[i + 1].isalnum():
                return False
            i += 2
        elif body[i] in ".+*?()|[]{}^$":
            return False
        else:
            i += 1
    return True


def _rand(alphabet, n):
    rng = random.SystemRandom()
    return "".join(rng.choice(alphabet) for _ in range(n))


def _seg(alphabet):
    return _rand(alphabet, 24) + _rand(string.digits, 6)


ROUND1_SHAPES = {  # value shapes the round-1 allowlists admitted; fresh values of each must be caught
    "snake label": lambda: _seg(string.ascii_lowercase) + "_" + _seg(string.ascii_lowercase),
    "96-hex digest": lambda: _rand("0123456789abcdef", 96),
    "snake .bin name": lambda: _seg(string.ascii_lowercase) + "_" + _seg(string.ascii_lowercase) + ".bin",
    "hyphenated name": lambda: _seg(string.ascii_lowercase) + "-" + _seg(string.ascii_lowercase),
    "UPPER label": lambda: _seg(string.ascii_uppercase) + "-" + _seg(string.ascii_uppercase),
    "slash prose": lambda: "/".join(_rand(string.ascii_lowercase, 24) for _ in range(3)),
    "numeric range label": lambda: _rand(string.ascii_lowercase, 20) + "12..34_" + _rand(string.ascii_lowercase, 20),
    "40-hex commit id": lambda: _rand("0123456789abcdef", 40),
}


@unittest.skipUnless(helpers.have("gitleaks"), "gitleaks not installed")
class SyntheticSecretTests(unittest.TestCase):
    def setUp(self):
        self.root = helpers.scratch_repo(self)
        helpers.write(self.root, ".gitleaks.toml", helpers.read(os.path.join(helpers.REPO, ".gitleaks.toml")))
        policy = helpers.tmpdir(self)
        self.config = helpers.write(policy, ".gitleaks.toml", helpers.read(os.path.join(self.root, ".gitleaks.toml")))
        helpers.git(self.root, "add", ".gitleaks.toml")
        helpers.git(self.root, "commit", "-q", "-m", "config")
        self.token = synthetic_token()

    def scan(self, mode="tree", log_range=None, folder=None):
        report = os.path.join(helpers.tmpdir(self), "report.json")
        result = secrets.scan(mode, report, log_range, root=self.root,
                              config=self.config, folder=folder)
        self.assertFalse(self.token in repr(result.as_dict()), "result exposes the synthetic value")
        if os.path.exists(report):
            self.assertFalse(self.token in helpers.read(report), "report exposes the synthetic value")
        return result

    def assert_caught_in_all_modes(self, rel):
        helpers.write(self.root, rel, 'api_key = "%s"\n' % self.token)
        self.assertEqual(self.scan().status, "fail", rel)
        helpers.git(self.root, "add", rel)
        self.assertEqual(self.scan("staged").status, "fail", rel)
        helpers.git(self.root, "commit", "-q", "-m", "c")
        self.assertEqual(self.scan("outgoing", "HEAD~1..HEAD").status, "fail", rel)

    def test_new_file_with_token_is_caught_in_tree_staged_and_outgoing(self):
        self.assert_caught_in_all_modes("src/settings.py")

    def test_inline_annotations_cannot_clear_a_finding(self):
        rel = "settings.txt"
        data = 'api_key = "%s" # gitleaks:allow\n' % self.token
        helpers.write(self.root, rel, data)
        helpers.git(self.root, "add", rel)
        folder = helpers.tmpdir(self)
        helpers.write(folder, rel, data)
        for mode in ("tree", "staged", "dir"):
            with self.subTest(mode=mode):
                self.assertEqual(self.scan(mode, folder=folder).details.get("finding_count"), 1)
        helpers.git(self.root, "commit", "-qm", "synthetic fixture")
        self.assertEqual(self.scan("outgoing", "HEAD^..HEAD").details.get("finding_count"), 1)

    def test_source_root_ignore_file_is_refused_without_using_its_contents(self):
        helpers.write(self.root, ".gitignore", "/.gitleaksignore\n")
        helpers.write(self.root, ".gitleaksignore", "# local scanner configuration\n")
        folder = helpers.tmpdir(self)
        helpers.write(folder, ".gitleaksignore", "# evidence scanner configuration\n")
        for mode in ("tree", "staged", "outgoing", "dir"):
            with self.subTest(mode=mode):
                result = self.scan(mode, "HEAD", folder=folder)
                self.assertEqual(result.status, "fail")
                self.assertIn(".gitleaksignore", result.summary)
        helpers.git(self.root, "add", "-f", ".gitleaksignore")
        self.assertEqual(self.scan("tree").status, "fail")

    def test_outgoing_includes_merge_resolution_and_side_branch_additions(self):
        base = helpers.git(self.root, "rev-parse", "HEAD")
        helpers.git(self.root, "checkout", "-qb", "side")
        helpers.write(self.root, "side.txt", 'api_key = "%s"\n' % self.token)
        helpers.git(self.root, "add", "side.txt")
        helpers.git(self.root, "commit", "-qm", "side fixture")
        side = helpers.git(self.root, "rev-parse", "--short=12", "HEAD")
        helpers.git(self.root, "checkout", "-q", "main")
        helpers.git(self.root, "commit", "--allow-empty", "-qm", "diverge")
        helpers.git(self.root, "merge", "--no-commit", "--no-ff", "side")
        helpers.write(self.root, "resolution.txt", 'api_key = "%s"\n' % synthetic_token())
        helpers.git(self.root, "add", "resolution.txt")
        helpers.git(self.root, "commit", "-qm", "merge fixture")
        merge = helpers.git(self.root, "rev-parse", "--short=12", "HEAD")
        helpers.git(self.root, "rm", "resolution.txt", "side.txt")
        helpers.git(self.root, "commit", "-qm", "remove fixtures")
        for span in (base + "..HEAD", "HEAD"):
            with self.subTest(span=span):
                result = self.scan("outgoing", span)
                self.assertEqual(result.status, "fail")
                pairs = {(row["file"], row["commit"]) for row in result.details["findings"]}
                self.assertIn(("side.txt", side), pairs)
                self.assertIn(("resolution.txt", merge), pairs)

    def test_checked_in_config_scans_when_used_directly_by_merge(self):
        folder = helpers.tmpdir(self)
        report = os.path.join(helpers.tmpdir(self), "scan.json")
        helpers.write(folder, "evidence.txt", 'api_key = "%s"\n' % self.token)
        cmd = ["gitleaks", "dir", ".", "--config", self.config, "--redact=100",
               "--no-banner", "--log-level", "error", "--report-format", "json", "--report-path", report]
        code, _, _, _ = secrets.common.run(cmd, cwd=folder)
        self.assertEqual(code, 1)
        rows = json.loads(helpers.read(report))
        self.assertEqual([row["File"] for row in rows], ["evidence.txt"])
        self.assertTrue(all(row["Secret"] == "REDACTED" for row in rows))

    def test_bedrock_rule_exception_is_limited_to_its_definition(self):
        path = ".gitleaks.toml"
        policy = helpers.read(self.config)
        marker = re.search(r"(?<=regex = ''')bedrock-api-key-[A-Za-z0-9]+", policy)[0]
        token = marker + synthetic_token(96)
        self.assertEqual(self.scan().status, "pass")
        self.assertEqual(self.scan("outgoing", "HEAD").status, "pass")
        helpers.write(self.root, path, policy + '# synthetic probe: ' + token + "\n")
        helpers.git(self.root, "add", path)
        self.config = os.path.join(self.root, path)
        for mode in ("tree", "staged"):
            with self.subTest(mode=mode):
                result = self.scan(mode)
                self.assertTrue(any(r["rule"] == "aws-amazon-bedrock-api-key-short-lived" and r["file"] == path
                                    and r["line"] == policy.count("\n") + 1 for r in result.details.get("findings", [])))
        helpers.git(self.root, "commit", "-qm", "synthetic probe")
        result = self.scan("outgoing", "HEAD^..HEAD")
        self.assertTrue(any(r["rule"] == "aws-amazon-bedrock-api-key-short-lived" and r["file"] == path
                            and r["line"] == policy.count("\n") + 1 for r in result.details.get("findings", [])))

    def test_external_rules_and_default_inheritance_are_refused(self):
        pristine = helpers.read(self.config)
        for variant in (
            pristine + '\n[[rules]]\nid = "github-pat"\nregex = "synthetic"\n',
            pristine + '\n[[ "rules" . "allowlists" ]]\npaths = ["synthetic"]\n',
            pristine.replace('useDefault = false', 'useDefault = true'),
        ):
            with open(self.config, "w", encoding="utf-8") as handle:
                handle.write(variant)
            result = self.scan()
            self.assertEqual(result.status, "fail")
            self.assertIn("pinned rules", result.summary)

    def test_modified_vendored_rules_are_refused(self):
        with open(self.config, "rb") as handle:
            policy = handle.read()
        with open(self.config, "wb") as handle:
            handle.write(policy.replace(secrets.RULES_START, secrets.RULES_START + b"\n", 1))
        result = self.scan()
        self.assertEqual(result.status, "fail")
        self.assertIn("pinned rules", result.summary)

    def test_svg_and_lockfiles_are_scanned(self):
        self.assert_history_findings(("docs/diagram.svg", "gradle.lockfile", "package-lock.json"))

    def test_binary_classified_index_and_history_are_scanned(self):
        helpers.write(self.root, ".gitattributes", "attributed.txt -diff\n")
        self.assert_history_findings(("attributed.txt", "nul.txt"), nul_path="nul.txt")

    def test_tree_and_staged_scan_all_names_and_content_types(self):
        fixtures = {
            "relay.broker.toml": b"", "docs.bridge.md": b"", "notes.gz.txt": b"", "x.mz": b"",
            "pdf.txt": b"%PDF-1.4", "postscript.txt": b"%!", "rtf.txt": b"{\\rtf1",
            "flash-compressed.txt": b"CWS", "flash.txt": b"FWS", "sqlite.txt": b"SQLite format 3\0",
            "opentype.txt": b"OTTO\0", "truetype.txt": b"\0\1\0\0\0",
            "ole.txt": b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1",
            'docs/quoted "name".txt': b"", "docs/café.txt": b"",
        }
        for path, prefix in fixtures.items():
            full = helpers.write(self.root, path, "")
            with open(full, "wb") as output:
                output.write(prefix + b'\napi_key = "' + self.token.encode() + b'"\n')
        for mode in ("tree", "staged"):
            with self.subTest(mode=mode):
                if mode == "staged":
                    helpers.git(self.root, "add", "-A")
                    helpers.write(self.root, "relay.broker.toml", "# different working-tree bytes\n")
                rows = self.scan(mode).details.get("findings", [])
                self.assertEqual({r["file"] for r in rows if r["rule"] == "generic-api-key"}, set(fixtures))

    def test_unanchored_extra_allowlist_path_is_refused(self):
        literal = "'''" + "^reviewed$" + "'''"
        extra = "'''" + "." + "'''"
        with open(self.config, "a", encoding="utf-8") as policy:
            policy.write('\n[[allowlists]]\ndescription = "synthetic policy"\n'
                         'targetRules = ["generic-api-key"]\ncondition = "AND"\nregexTarget = "secret"\n'
                         f"regexes = [{literal}]\npaths = [{literal}, {extra}]\n")
        result = self.scan()
        self.assertEqual(result.status, "fail")
        self.assertIn("pinned rules", result.summary)

    def test_snapshot_does_not_touch_an_alternate_index(self):
        index = os.path.join(helpers.tmpdir(self), "scratch-index")
        path = "alternate.txt"
        with mock.patch.dict(os.environ, GIT_INDEX_FILE=index):
            helpers.git(self.root, "read-tree", "HEAD")
            helpers.write(self.root, path, 'api_key = "' + self.token + '"\n')
            helpers.git(self.root, "add", path)
            before = secrets.common.sha384_file(index)
            result = self.scan("staged")
            self.assertIn(path, {row["file"] for row in result.details["findings"]})
            self.assertEqual(secrets.common.sha384_file(index), before)
        self.assertNotIn(path, helpers.git(self.root, "ls-files"))

    def assert_history_findings(self, paths, nul_path=None):
        token = "gh" + "p_" + self.token[:36]
        for path in paths:
            prefix = "\0\n" if path == nul_path else ""
            helpers.write(self.root, path, prefix + "value = " + token + "\n")
        helpers.git(self.root, "add", "-A")
        for mode in ("tree", "staged"):
            with self.subTest(mode=mode):
                rows = self.scan(mode).details.get("findings", [])
                self.assertEqual({r["file"] for r in rows if r["rule"] == "github-pat"}, set(paths))
        base = helpers.git(self.root, "rev-parse", "HEAD")
        helpers.git(self.root, "commit", "-qm", "synthetic fixtures")
        helpers.git(self.root, "rm", *paths)
        helpers.git(self.root, "commit", "-qm", "remove synthetic fixtures")
        rows = self.scan("outgoing", base + "..HEAD").details.get("findings", [])
        self.assertEqual({r["file"] for r in rows if r["rule"] == "github-pat"}, set(paths))

    def test_missing_outgoing_revision_is_refused(self):
        result = self.scan("outgoing", "f" * 40 + "..HEAD")
        self.assertEqual(result.status, "fail")
        self.assertIn("could not resolve outgoing Git history", result.summary)

    def test_git_error_in_scanner_stderr_refuses_empty_report(self):
        run = secrets.common.run

        def scanner_error(cmd, **kwargs):
            if cmd[0] != "gitleaks":
                return run(cmd, **kwargs)
            with open(cmd[cmd.index("--report-path") + 1], "w", encoding="utf-8") as handle:
                handle.write("[]")
            return 0, b"", b"ERR [git] fatal: synthetic error", 0.1

        with mock.patch.object(secrets.common, "run", side_effect=scanner_error):
            result = self.scan("outgoing", "HEAD")
        self.assertEqual(result.status, "fail")
        self.assertEqual(result.details["commits_scanned"], 1)
        self.assertIn("error while reading Git history", result.summary)

    def flagged(self, report, mode):
        """(file, line) of every finding the wrapper does not clear as a pinned file."""
        pins = secrets.load_fixtures()
        with open(report, encoding="utf-8") as handle:
            findings = json.load(handle) or []
        return set((f["File"], f["StartLine"]) for f in findings
                   if not secrets.cleared_fixture(f, mode, self.root, pins))

    def scan_report(self, mode="tree", log_range=None):
        report = os.path.join(helpers.tmpdir(self), "report.json")
        result = secrets.scan(mode, report, log_range, root=self.root, config=self.config)
        self.assertNotIn("redaction check failed", result.summary)
        text = helpers.read(report)
        for value in getattr(self, "values", {}).values():
            self.assertNotIn(value, text)
        return result, self.flagged(report, mode)

    def fresh_values(self):
        """One fresh value per round-1 shape, each confirmed as a finding in a control file."""
        self.values = {}
        for _ in range(20):
            for name, make in ROUND1_SHAPES.items():
                self.values.setdefault(name, make())
            helpers.write(self.root, "control/new.py", self.lines(self.values))
            _, flagged = self.scan_report()
            names = list(self.values)
            missed = [names[i] for i in range(len(names)) if ("control/new.py", i + 1) not in flagged]
            if not missed:
                return self.values
            for name in missed:  # a random value can contain a gitleaks stopword; draw again
                del self.values[name]
        self.fail("could not draw values that the default rules flag")

    @staticmethod
    def lines(values):
        return "".join('api_key_%d = "%s"\n' % (i, v) for i, v in enumerate(values.values()))

    def exempt_paths(self):
        paths = [b[1][0] for b in allowlist_blocks()] + [PINNED_MANIFEST]
        return sorted(set(paths))

    def test_fresh_values_of_every_round1_shape_are_caught_in_every_exempt_file(self):
        """R-1: control path versus each exempt path (real reviewed bytes plus fresh values)."""
        values = self.fresh_values()
        expected = set()
        for rel in self.exempt_paths():
            data = self.real_bytes(rel) or b"// exempt path, synthetic content\n"
            data += b"" if data.endswith(b"\n") else b"\n"
            start = data.count(b"\n")
            helpers.write(self.root, rel, data.decode("utf-8") + self.lines(values))
            expected |= set((rel, start + i + 1) for i in range(len(values)))
        os.remove(os.path.join(self.root, "control/new.py"))
        result, flagged = self.scan_report()
        self.assertEqual(result.status, "fail")
        self.assertEqual(expected - flagged, set())
        helpers.git(self.root, "add", "-A")
        result, flagged = self.scan_report("staged")
        self.assertEqual(expected - flagged, set())
        helpers.git(self.root, "commit", "-q", "-m", "c")
        result, flagged = self.scan_report("outgoing", "HEAD~1..HEAD")
        self.assertEqual(expected - flagged, set())

    @staticmethod
    def real_bytes(rel, limit=1 << 20):
        """The reviewed file's bytes, or None above 1 MB (the 6.7 MB frozen Rust module) or for a
        historical path no longer in the tree: an exact-value allowlist does not depend on the
        rest of the file, so its path suffices."""
        path = os.path.join(helpers.REPO, rel)
        if not os.path.exists(path) or os.path.getsize(path) > limit:
            return None
        with open(path, "rb") as handle:
            return handle.read()

    def test_reviewed_values_clear_only_in_their_own_files(self):
        # Historical allowlists need not have their old literal in today's prose.
        # Keep exercising all historical paths with fresh values in the negative test.
        active = {p for desc, paths, _ in allowlist_blocks() if "historical" not in desc for p in paths}
        active.add(PINNED_MANIFEST)
        self.assertIn(REVIEWED_VALUE, active)
        self.assertIsNotNone(self.real_bytes(REVIEWED_VALUE))
        present = sorted(rel for rel in active if os.path.exists(os.path.join(helpers.REPO, rel)))
        small = [rel for rel in present if self.real_bytes(rel) is not None]
        self.assertGreaterEqual(len(small), len(present) - 1)
        for rel in small:
            os.makedirs(os.path.dirname(os.path.join(self.root, rel)), exist_ok=True)
            shutil.copyfile(os.path.join(helpers.REPO, rel), os.path.join(self.root, rel))
        result, flagged = self.scan_report()
        self.assertEqual((result.status, flagged), ("pass", set()))
        os.makedirs(os.path.join(self.root, "control"))
        for i, rel in enumerate(small):
            shutil.copyfile(os.path.join(helpers.REPO, rel), os.path.join(self.root, "control", "%02d.txt" % i))
        _, flagged = self.scan_report()
        self.assertEqual(set(f for f, _ in flagged), set("control/%02d.txt" % i for i in range(len(small))))

    def test_allowlists_for_removed_files_are_marked_historical(self):
        """A block kept only for history scans (D-1) must say so, so stale blocks stay visible."""
        for desc, paths, _ in allowlist_blocks():
            if not os.path.exists(os.path.join(helpers.REPO, paths[0])):
                self.assertIn("historical", desc, paths[0])

    def test_allowlists_hold_exact_values_only(self):
        """R-1: no open value shapes: every value regex is an anchored, escaped literal."""
        blocks = allowlist_blocks()
        self.assertGreaterEqual(len(blocks), 1)
        for desc, paths, regexes in blocks:
            self.assertTrue(paths and regexes, desc)
            if desc == BEDROCK_DEFINITION:
                self.assertEqual(paths, [".gitleaks.toml"])
                self.assertEqual(len(regexes), 1)
                self.assertTrue(regexes[0].startswith(r"^\n?regex = '{3}"))
                self.assertTrue(regexes[0].endswith(r"'{3}\r?$"))
            else:
                for rx in regexes:
                    self.assertTrue(is_anchored_literal(rx), desc)

    def test_every_allowlist_is_conditioned_on_the_value_or_definition_line(self):
        text = helpers.read(os.path.join(helpers.REPO, ".gitleaks.toml"))
        for block in text.split("[[allowlists]]")[1:]:
            self.assertIn('condition = "AND"', block)
            if BEDROCK_DEFINITION in block:
                self.assertIn('regexTarget = "line"', block)
                self.assertIn('targetRules = ["aws-amazon-bedrock-api-key-short-lived"]', block)
            else:
                self.assertIn('regexTarget = "secret"', block)
            self.assertRegex(block, r"regexes = \[")
            self.assertRegex(block, r"targetRules = \[")

    def test_pinned_manifest_clears_only_with_its_exact_bytes(self):
        self.assertIn((PINNED_MANIFEST, "generic-api-key"), secrets.load_fixtures())
        with open(os.path.join(helpers.REPO, PINNED_MANIFEST), "rb") as handle:
            data = handle.read()
        helpers.write(self.root, PINNED_MANIFEST, data.decode("utf-8"))
        result = self.scan()
        self.assertEqual(result.status, "pass")
        self.assertGreater(result.details["pinned_fixtures_cleared"], 0)
        helpers.write(self.root, PINNED_MANIFEST, data.decode("utf-8").replace("{", "{ ", 1))
        self.assertEqual(self.scan().status, "fail")
        helpers.write(self.root, "src/copy.json", data.decode("utf-8"))
        os.remove(os.path.join(self.root, PINNED_MANIFEST))
        self.assertEqual(self.scan().status, "fail")

    def test_private_key_block_outside_allowlisted_seeds_is_caught(self):
        body = "".join(random.SystemRandom().choice(string.ascii_letters) for _ in range(64))
        helpers.write(self.root, "keys/new.pem", pem(body))
        self.assertEqual(self.scan().status, "fail")

    def test_seed_fixture_path_with_other_bytes_is_caught(self):
        body = "".join(random.SystemRandom().choice(string.ascii_letters) for _ in range(64))
        helpers.write(self.root, SEED, pem(body))
        self.assertEqual(self.scan().status, "fail")
        helpers.git(self.root, "add", SEED)
        self.assertEqual(self.scan("staged").status, "fail")

    def test_seed_fixture_clears_only_with_its_pinned_bytes(self):
        with open(os.path.join(helpers.REPO, SEED), "rb") as handle:
            data = handle.read()
        self.assertIn((SEED, "private-key"), secrets.load_fixtures())
        self.assertEqual(secrets.load_fixtures()[(SEED, "private-key")], {hashlib.sha384(data).hexdigest()})
        path = os.path.join(self.root, SEED)
        os.makedirs(os.path.dirname(path))
        with open(path, "wb") as handle:
            handle.write(data)
        result = self.scan()
        self.assertEqual(result.status, "pass")
        self.assertEqual(result.details["pinned_fixtures_cleared"], 1)

    def test_git_ignored_files_are_never_scanned_in_tree_mode(self):
        helpers.write(self.root, ".gitignore", "target/\n.env.local\n")
        helpers.write(self.root, "target/debug/x.txt", 'api_key = "%s"\n' % self.token)
        helpers.write(self.root, ".env.local", 'api_key = "%s"\n' % self.token)
        result = self.scan()
        self.assertEqual(result.status, "pass")
        self.assertEqual(result.details["files_scanned"], 2)  # .gitleaks.toml and .gitignore only

    def test_invalid_outgoing_range_is_refused(self):
        self.assertEqual(self.scan("outgoing", "--all").status, "fail")


class ScanPlanTests(unittest.TestCase):
    def test_author_check_runs_tree_and_staged_scans(self):
        for tier in ("fast", "full"):
            names = [name for name, _ in checkrun.plan(tier, False, None)]
            self.assertIn("secrets:tree", names)
            self.assertIn("secrets:staged", names)


if __name__ == "__main__":
    unittest.main()
