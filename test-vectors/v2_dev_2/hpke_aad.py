"""Generate independent v2_dev_2 HPKE AAD known-answer vectors."""

import argparse
import csv
import hashlib
import io
from pathlib import Path
from struct import pack

OUTPUT = Path(__file__).with_suffix(".tsv")
VERSIONS = (0x0003, 0x8004)
# Public local profile identifiers from the 2026-11-10 OQ-1 technical decision.
LOGIN_ENVIRONMENTS = {
    0x0003: b"sigrelay-dev-2-main-------------",
    0x8004: b"sigrelay-dev-2-proto------------",
}


def tuple_bytes(version):
    return pack(">4H", 1, version, 0x8003, 1)


def message_header(version, direction):
    # A.5: use distinct ids and asymmetric indices to distinguish their positions.
    return b"".join((
        tuple_bytes(version),
        bytes([0x11]) * 32,
        pack(">H", direction),
        bytes([0x22]) * 48,
        pack(">H", 0),
        bytes([0x33]) * 32,
        pack(">3Q", 4, 9, 2),
        bytes([0x44]) * 32,
        bytes([0x55]) * 32,
        pack(">Q2H", 0x0102030405060708, 0x8001, 0x8700),
    ))


def login_header(version):
    # A.14a: the derived header includes the pinned key id and generation.
    return b"".join((
        tuple_bytes(version),
        LOGIN_ENVIRONMENTS[version],
        bytes([0x62]) * 32,
        bytes([0x73]) * 32,
        bytes([0x84]) * 32,
        pack(">2Q", 2, 0x1112131415161718),
    ))


def frame(frame_type, object_type, body):
    # V2-ENC-001, V2-VER-004: SRBE-1 with an Appendix A header-core schema.
    return pack(">4s4HI", b"SRB1", 1, frame_type, object_type, 0x8000, len(body)) + body


def digest(version, object_type, core):
    # V2-CRY-004, V2-WIRE-001: hash the entire ObjectDigestFrame.
    body = pack(">4HI", 1, version, 0x8003, object_type, len(core)) + core
    return hashlib.sha384(frame(1, object_type, body)).digest()


def aad(version, object_type, purpose, header_digest):
    # V2-CRY-004, §5.4: HpkeAadFrame commits the exact header digest.
    return frame(4, object_type, pack(">4H", 1, version, 0x8003, purpose) + header_digest)


def cases(version, object_type, purpose, core, deadline_offset):
    changed = bytearray(core)
    changed[deadline_offset + 7] ^= 1
    for name, body, header_digest in (
        ("canonical", core, digest(version, object_type, core)),
        ("changed_core", changed, digest(version, object_type, changed)),
        ("wrong_digest", core, hashlib.sha384(core).digest()),
    ):
        yield name, body.hex(), aad(version, object_type, purpose, header_digest).hex()


def render():
    output = io.StringIO()
    writer = csv.writer(output, delimiter="\t", lineterminator="\n")
    writer.writerow(("version", "call_site", "case", "header_core_hex", "aad_hex"))
    for version in VERSIONS:
        contexts = (
            ("message_send", 0x8105, 0x8006, message_header(version, 0x8300), 212),
            ("message_open", 0x8105, 0x8006, message_header(version, 0x8301), 212),
            ("login", 0x811F, 0x800A, login_header(version), 144),
        )
        for call_site, object_type, purpose, core, deadline_offset in contexts:
            for row in cases(version, object_type, purpose, core, deadline_offset):
                writer.writerow((f"{version:04x}", call_site, *row))
    return output.getvalue().encode("ascii")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="compare without writing")
    args = parser.parse_args()
    expected = render()
    if args.check:
        if not OUTPUT.exists() or OUTPUT.read_bytes() != expected:
            parser.exit(1, f"{OUTPUT.name} differs from the independent generator\n")
        print(f"{OUTPUT.name}: PASS")
    else:
        OUTPUT.write_bytes(expected)


if __name__ == "__main__":
    main()
