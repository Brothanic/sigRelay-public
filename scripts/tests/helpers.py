"""Shared helpers for the machinery tests (python3 -m unittest discover -s scripts/tests -t .)."""

import os
import shutil
import subprocess
import sys
import tempfile

SCRIPTS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
REPO = os.path.dirname(SCRIPTS)
if SCRIPTS not in sys.path:
    sys.path.insert(0, SCRIPTS)


from lib import common


def have(tool):
    return shutil.which(tool) is not None


def tmpdir(test):
    path = tempfile.mkdtemp(prefix="sigrelay-gates-test-")
    test.addCleanup(shutil.rmtree, path, True)
    return path


def git(cwd, *args, check=True):
    env = dict(os.environ, GIT_AUTHOR_NAME="t", GIT_AUTHOR_EMAIL="t@example.invalid",
               GIT_COMMITTER_NAME="t", GIT_COMMITTER_EMAIL="t@example.invalid", GIT_CONFIG_GLOBAL=os.devnull,
               GIT_CONFIG_NOSYSTEM="1")
    code, out, err, _ = common.run(["git"] + list(args), cwd=cwd, env=env)
    if check and code != 0:
        raise AssertionError("git %s failed: %s" % (" ".join(args), err.decode()))
    return out.decode().strip()


def write(root, rel, text):
    path = os.path.join(root, rel)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as handle:
        handle.write(text)
    return path


def scratch_repo(test, with_machinery=False):
    """A scratch Git repository; optionally with a copy of scripts/, hooks/ and the root configs."""
    root = tmpdir(test)
    git(root, "init", "-q", "-b", "main")
    if with_machinery:
        shutil.copytree(os.path.join(REPO, "scripts", "lib"), os.path.join(root, "scripts", "lib"),
                        ignore=shutil.ignore_patterns("__pycache__"))
        for name in ("check", "merge", "health", "install-hooks"):
            shutil.copy2(os.path.join(REPO, "scripts", name), os.path.join(root, "scripts", name))
        shutil.copytree(os.path.join(REPO, "hooks"), os.path.join(root, "hooks"))
        for name in (".gitleaks.toml", "rust-toolchain.toml", "deny.toml", "clippy.toml"):
            shutil.copyfile(os.path.join(REPO, name), os.path.join(root, name))
        write(root, ".github/workflows/checks.yml", read(os.path.join(REPO, ".github/workflows/checks.yml")))
        write(root, "gates/path-policy.toml", read(os.path.join(REPO, "gates", "path-policy.toml")))
        write(root, "gates/evidence-policy.json", read(os.path.join(REPO, "gates", "evidence-policy.json")))
        write(root, "gates/toolchains.toml", read(os.path.join(REPO, "gates", "toolchains.toml")))
        write(root, "gates/postgres-pin.toml", read(os.path.join(REPO, "gates", "postgres-pin.toml")))
        write(root, "gates/path-debt.txt", "# none\n")
        write(root, "gates/fmt-debt.toml", "file = []\n")
        write(root, ".gitignore", "target/\n__pycache__/\n")
    return root


def read(path):
    with open(path, encoding="utf-8") as handle:
        return handle.read()


def run_py(test, root, code):
    """Run python code inside a scratch copy of the machinery (cwd root, scripts/ on sys.path).

    Library functions use their own checkout as the repository, so anything that runs git
    must execute in the scratch copy, never against this checkout."""
    script = "import sys\nsys.dont_write_bytecode = True\nsys.path.insert(0, 'scripts')\n" + code
    code, out, err, _ = common.run([sys.executable, "-c", script], cwd=root, timeout=180)
    return code, out.decode() + err.decode()
