"""Go toolchain pin (process 7), required only for scoped Go modules."""

import os
import re

from . import common, sources, tomlmini

VERSION = r"[0-9]+\.[0-9]+\.[0-9]+"


def load_pin():
    pin = tomlmini.load(os.path.join(common.GATES, "toolchains.toml")).get("go")
    if not isinstance(pin, dict) or any(not isinstance(pin.get(k), str) or not re.fullmatch(pattern, pin[k])
                                       for k, pattern in (("version", VERSION), ("linux_sha256", r"[0-9a-f]{64}"))):
        raise ValueError("invalid Go pin")
    return pin


def toolchain():
    if not any(os.path.basename(p) == "go.mod" for p in sources.Source("tree").paths()):
        return common.Result("go:toolchain", "pass", "no Go modules in scope")
    try:
        pin = load_pin()
    except (OSError, ValueError):
        return common.Result("go:toolchain", "fail", "gates/toolchains.toml missing or invalid")
    details = {"pinned": pin["version"]}
    code, out, _, seconds = common.run(["go", "version"], timeout=30,
                                       env={"GOTOOLCHAIN": "local", "GOENV": "off", "GOWORK": "off"})
    details["exit_code"] = code
    if code != 0:
        reason = "missing or not executable" if code == 127 else "version command failed (exit %d)" % code
        return common.Result("go:toolchain", "fail", "Go %s; expected %s" % (reason, pin["version"]),
                             details, seconds)
    # Admit only the standard release response; never echo arbitrary tool output.
    match = re.fullmatch(rb"go version go(" + VERSION.encode() + rb") [a-z0-9]+/[a-z0-9]+\s*", out)
    actual = match.group(1).decode("ascii") if match else None
    details["go"] = actual
    if actual != pin["version"]:
        return common.Result("go:toolchain", "fail", "Go on PATH does not match pin; expected %s" % pin["version"],
                             details, seconds)
    if not root_matches(pin["version"]):
        return common.Result("go:toolchain", "fail", "explicit GOROOT does not match pinned Go release",
                             details, seconds)
    return common.Result("go:toolchain", "pass", "Go %s matches the pin" % actual, details, seconds)


def root_matches(version):
    """Cheap consistency check of an explicit GOROOT, without recording paths/output."""
    root = os.environ.get("GOROOT")
    if not root:
        return True
    try:
        with open(os.path.join(root, "VERSION"), "rb") as handle:
            return handle.readline(128).strip() == ("go" + version).encode("ascii")
    except OSError:
        return False
