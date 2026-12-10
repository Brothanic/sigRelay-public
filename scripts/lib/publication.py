"""Check publication inputs for device and workstation details."""

from hashlib import sha256
import os
import re

from . import common

_OCTET = rb"(?:25[0-5]|2[0-4][0-9]|1[0-9]{2}|[1-9]?[0-9])"
_PRIVATE_PREFIX = (
    rb"(?:10\." + _OCTET + rb"|172\.(?:1[6-9]|2[0-9]|3[01])|192\.168"
    rb"|100\.(?:6[4-9]|[7-9][0-9]|1[01][0-9]|12[0-7]))"
)
_SERIAL_TOKEN = re.compile(rb"(?<![A-Z0-9])([A-Z0-9]{11})(?![A-Z0-9])", re.I)
_DEVICE_SERIAL_SHA256 = "7c3c95ad0ae0dbb112c9ca42c4717c4704c8bb5e2d252cec25b43176c2830a89"
_RULES = {
    # Shorter decimal values also occur in released vectors. Require a label for 17 digits.
    "Discord snowflake ID": re.compile(
        rb"(?<![0-9a-f.])[0-9]{18,20}(?![0-9a-f])"
        rb"|\b(?:Discord(?:[ \t]+(?:message|instruction)(?:[ \t]+ID)?)?|"
        rb"owner(?:[ \t]+(?:instruction|approval|clarification|resumption))?)"
        rb"[ \t:`#]*[0-9]{17,20}(?![0-9])", re.I),
    "Syncthing device ID": re.compile(
        rb"(?<![A-Z2-7])[A-Z2-7]{7}(?:-[A-Z2-7]{7}){6,7}(?![A-Z2-7]|-[A-Z2-7])", re.I),
    "private IPv4": re.compile(rb"(?<![0-9.])" + _PRIVATE_PREFIX + rb"\." + _OCTET
                               + rb"\." + _OCTET + rb"(?![0-9]|\.[0-9])"),
    "home path": re.compile(rb"/Users/[A-Za-z0-9_.-]+|(?:(?<![\w/-])|file://)/home/[A-Za-z0-9_.-]+"
                            rb"|[A-Z]:[\\/]+Users[\\/]+[A-Za-z0-9_.-]+", re.I),
    "private workspace reference": re.compile(rb"sigrelay[-]workspace", re.I),
}


def matches(data, *, serial_sha256=_DEVICE_SERIAL_SHA256):
    findings = [label for label, pattern in _RULES.items() if pattern.search(data)]
    if any(sha256(token[0].upper()).hexdigest() == serial_sha256
           for token in _SERIAL_TOKEN.finditer(data)):
        findings.append("device serial")
    return findings


def check(source):
    paths = [path for path in source.paths()
             if not any(part.startswith(".env") for part in path.split("/"))]
    findings = []
    for path, data in source.read_many(paths):
        path_matches = matches(os.fsencode(path))
        label = "[redacted path]" if path_matches else path
        for rule in sorted(set(path_matches + matches(data))):
            findings.append({"path": label, "rule": rule})
    summary = ("%d file/rule finding(s)" % len(findings) if findings
               else "no device or Discord identifiers, private IPv4 addresses, home paths or private workspace references")
    return common.Result("publication-scrub", "fail" if findings else "pass", summary,
                         {"findings": findings[:200]})
