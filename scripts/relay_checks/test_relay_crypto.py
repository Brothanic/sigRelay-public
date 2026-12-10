"""Relay-only feature boundaries: compiled independently of workspace clients."""
import os
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from lib import cacheenv, common
import unittest

class RelayCrypto(unittest.TestCase):
    def check_profile(self, profile):
        root = Path(__file__).resolve().parents[2]
        for subcommand, extra in [("test", ["--lib"]), ("clippy", ["--all-targets", "--", "-D", "warnings", "-A", "clippy::disallowed_methods", "-A", "clippy::disallowed_types"])]:
            cmd = ["cargo", subcommand, "--locked"] + ([] if os.environ.get("SIGRELAY_CHECK_ONLINE") == "1" else ["--offline"]) + ["-p", "sigrelay-crypto",
                   "--no-default-features", "--features", profile + ",relay-login"] + extra
            env = cacheenv.environment(root)
            problem = cacheenv.writable(env, ("CARGO_HOME",))
            self.assertIsNone(problem, problem)
            code, out, err, _ = common.run(cmd, cwd=root / "core", env=env, timeout=180)
            reason = "relay-only " + profile + " " + subcommand + " failed (exit %d)" % code
            if os.environ.get("SIGRELAY_CHECK_ONLINE") != "1" and cacheenv.offline_miss(out + (err or b"")):
                reason = "offline Cargo dependency cache miss"
            reason += ("; provision missing dependencies: scripts/check --fast --online --only crypto-relay-only"
                       if cacheenv.offline_miss(out + (err or b"")) else "; see raw gate log")
            self.assertEqual(code, 0, reason)

    def test_relay_only_main(self):
        self.check_profile("v2-dev-2")

    def test_relay_only_proto(self):
        self.check_profile("v2-dev-2-proto")
