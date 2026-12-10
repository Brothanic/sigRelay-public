"""Full gate: independent HPKE corpus with verified, pinned Go modules."""
import os
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from lib import cacheenv, common
import unittest


def go_environment(online):
    return dict(os.environ, **cacheenv.environment(common.ROOT), GOENV="off", GOWORK="off", GOTOOLCHAIN="local",
                GOPROXY="https://proxy.golang.org,direct" if online else "off",
                GOSUMDB="sum.golang.org" if online else "off", GOFLAGS="-mod=readonly -modcacherw")


def go_commands(online):
    return ([["go", "mod", "download"]] if online else []) + [
        ["go", "mod", "verify"], ["go", "run", "./cmd/u3vectors",
         "../../../contexts.tsv", "--check", "../../../hpke-u3.tsv"]]


class GoHpkeVectors(unittest.TestCase):
    def test_pinned_module_reproduces_hpke_corpus(self):
        root = Path(__file__).resolve().parents[2]
        module = root / "test-vectors/conformance/ed25519_parity/go_circl"
        online = os.environ.get("SIGRELAY_CHECK_ONLINE") == "1"
        provision = "scripts/check --full --online --only hpke-independent-go"
        env = go_environment(online)
        problem = cacheenv.writable(env, ("GOCACHE", "GOMODCACHE", "GOPATH"))
        self.assertIsNone(problem, problem)
        before = {path: path.read_bytes() for path in (module / "go.mod", module / "go.sum")}
        for command in go_commands(online):
            code, out, err, _ = common.run(command, cwd=module, env=env, timeout=120)
            detail = "Go HPKE command failed (exit %d)" % code
            if not online and cacheenv.offline_miss(out + (err or b"")):
                detail = "offline Go dependency cache miss"
            elif b"permission denied" in (out + (err or b"" )).lower():
                detail = "Go filesystem permission failure (check gate-owned caches and toolchain access)"
            detail += ("; provision missing dependencies from repository root: " + provision
                       if cacheenv.offline_miss(out + (err or b"")) else "; see raw gate log")
            self.assertEqual(code, 0, detail)
            self.assertTrue(all(path.read_bytes() == data for path, data in before.items()),
                            "Go verification changed go.mod/go.sum")
