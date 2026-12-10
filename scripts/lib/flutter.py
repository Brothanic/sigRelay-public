"""Flutter stable and bundled Dart pin (process 7), including Dart-only packages."""

import json
import os
import re

from . import common, sources, tomlmini

VERSION = r"[0-9]+\.[0-9]+\.[0-9]+"


def load_pin():
    """The reviewed Flutter/Dart pin; required only when a Dart/Flutter project is in scope."""
    pin = tomlmini.load(os.path.join(common.GATES, "toolchains.toml")).get("flutter")
    if not isinstance(pin, dict) or any(not isinstance(pin.get(k), str) or not re.fullmatch(pattern, pin[k])
                                       for k, pattern in (("version", VERSION), ("dart_version", VERSION),
                                                          ("linux_sha256", r"[0-9a-f]{64}"),
                                                          ("framework_revision", r"[0-9a-f]{40}"),
                                                          ("engine_revision", r"[0-9a-f]{40}"))):
        raise ValueError("invalid Flutter pin")
    return pin


def toolchain():
    if not any(os.path.basename(p) == "pubspec.yaml" for p in sources.Source("tree").paths()):
        return common.Result("flutter:toolchain", "pass", "no Dart/Flutter projects in scope")
    try:
        pin = load_pin()
    except (OSError, ValueError):
        return common.Result("flutter:toolchain", "fail", "gates/toolchains.toml missing or invalid")
    details = {"pinned": pin["version"], "dart_pinned": pin["dart_version"]}

    def result(status, summary, seconds=0.0):
        return common.Result("flutter:toolchain", status, summary, details, seconds)

    code, out, _, seconds = common.run(["flutter", "--version", "--machine"], timeout=30)
    details["flutter_exit_code"] = code
    if code != 0:
        reason = "missing or not executable" if code == 127 else "version command failed (exit %d)" % code
        return result("fail", "Flutter %s; expected %s stable" % (reason, pin["version"]), seconds)
    try:
        sdk = json.loads(out)
        version, dart, channel = sdk["frameworkVersion"], sdk["dartSdkVersion"], sdk["channel"]
        if not all(isinstance(v, str) and re.fullmatch(VERSION, v) for v in (version, dart)):
            raise ValueError("invalid SDK versions")
        # Only fixed vocabulary and version numbers enter the structured log.
        details.update({"flutter": version, "bundled_dart": dart, "stable": channel == "stable"})
    except (ValueError, KeyError, TypeError):
        return result("fail", "Flutter version response missing or invalid", seconds)
    if version != pin["version"] or dart != pin["dart_version"] or channel != "stable":
        return result("fail", "Flutter SDK does not match pin (expected %s stable, Dart %s)" % (
            pin["version"], pin["dart_version"]), seconds)
    for key, sdk_key in (("framework_revision", "frameworkRevision"), ("engine_revision", "engineRevision")):
        details[key] = sdk.get(sdk_key) if sdk.get(sdk_key) == pin[key] else None
        if sdk.get(sdk_key) != pin[key]:
            return result("fail", "Flutter revision differs from freeze", seconds)
    root = sdk.get("flutterRoot")
    if not isinstance(root, str):
        return result("fail", "Flutter root missing", seconds)
    rc, head, _, elapsed = common.run(["git", "-C", root, "rev-parse", "HEAD"], timeout=30)
    details["revision_exit_code"] = rc
    details["local_revision"] = pin["framework_revision"] if rc == 0 and head.strip() == \
        pin["framework_revision"].encode("ascii") else None
    seconds += elapsed
    if rc or head.decode().strip() != pin["framework_revision"]:
        return result("fail", "Flutter local Git revision differs from freeze", seconds)
    code, out, err, elapsed = common.run(["dart", "--version"], timeout=30)
    details["dart_exit_code"] = code
    seconds += elapsed
    if code != 0:
        reason = "missing or not executable" if code == 127 else "version command failed (exit %d)" % code
        return result("fail", "Dart %s; use Dart %s from pinned Flutter" % (reason, pin["dart_version"]), seconds)
    match = re.search(rb"^Dart SDK version: (" + VERSION.encode() + rb")(?=\s|$)", out + err, re.M)
    actual = match.group(1).decode("ascii") if match else None
    details["dart"] = actual
    if actual != pin["dart_version"]:
        return result("fail", "Dart on PATH does not match pin; use Dart %s from pinned Flutter" % (
            pin["dart_version"]), seconds)
    return result("pass", "Flutter %s stable and Dart %s match the pin" % (version, actual), seconds)
