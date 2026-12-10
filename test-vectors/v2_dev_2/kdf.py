"""Regenerate public KdfInfoCore and HKDF-SHA-384 vectors from the signed spec."""

import argparse
import csv
import hashlib
import hmac
import io
from pathlib import Path
import struct

OUTPUT = Path(__file__).with_suffix(".tsv")
PROFILES = {"ordinary": 0x0003, "proto": 0x8004}
SRBE = 0x0001
KDF_INFO = 0x8117


def pattern(start, length=32):
    return bytes(range(start, start + length))


def kdf_info(version, purpose, context, a, b, length):
    # V2-ENC-001/002, V2-VER-001/004 and A.17. HKDF uses the full object.
    body = struct.pack(">5H32sQQH", 0x0001, version, 0x8003, SRBE,
                       purpose, context, a, b, length)
    prefix = struct.pack(">4s4HI", b"SRB1", SRBE, KDF_INFO, KDF_INFO,
                         0x8000, len(body))
    return prefix + body


def hkdf(salt, ikm, info, length):
    # RFC 5869 extract/expand (V2-KDF-001). SHA-384 has a 48-octet digest.
    prk = hmac.digest(salt or bytes(48), ikm, hashlib.sha384)
    block = b""
    blocks = []
    for counter in range(1, (length + 47) // 48 + 1):
        block = hmac.digest(prk, block + info + bytes([counter]), hashlib.sha384)
        blocks.append(block)
    return b"".join(blocks)[:length]


def cases():
    incoming_p0, incoming_p1 = pattern(0x20), pattern(0x40)
    sm, sk = pattern(0x60), pattern(0x80)
    p0_a, p1_a = pattern(0x01), pattern(0xA0)
    direction = p0_a + p1_a  # V2-KDF-004 fixes IKM order to P0 then P1.
    empty = b""
    # name, purpose, salt, IKM, context, a, b, out_len
    yield "chain-init-p0", 0x9400, pattern(0xA0, 48), pattern(0x01), incoming_p0, 0, 0, 32
    yield "chain-init-p1", 0x9400, pattern(0xA0, 48), pattern(0xA1), incoming_p1, 0, 0, 32
    # V2-KDF-003: the prior A-chain value is salt; input is c_k || h_k.
    contribution_and_digest = pattern(0x40) + pattern(0xB0, 48)
    yield "chain-step-first", 0x9401, p0_a, contribution_and_digest, incoming_p0, 1, 0, 32
    yield "chain-step-later", 0x9401, p1_a, contribution_and_digest, incoming_p1, 0x0102, 0, 32
    yield "direction-initial", 0x9402, empty, direction, incoming_p0, 0, 0, 32
    yield "direction-asymmetric", 0x9402, empty, direction, incoming_p1, 3, 8, 32
    yield "direction-zero-salt", 0x9402, bytes(48), direction, incoming_p1, 3, 8, 32
    yield "receive-bootstrap", 0x9403, empty, sm, incoming_p0, 0, 0, 32
    yield "receive-slot", 0x9403, empty, sm, incoming_p0, 7, 0, 32
    yield "receive-off-slot", 0x9403, empty, sm, incoming_p0, 7, 2, 32
    for reserve in (1, 2, 3):
        yield f"reserve-off-slot-r{reserve}", 0x9404, empty, sm, incoming_p0, 7, 4 * 2 + reserve, 32
    # Maximum representable 4*j+3; this exercises the primitive's u64 boundary.
    yield "reserve-u64-max", 0x9404, empty, sm, incoming_p0, 7, 4 * (2**62 - 1) + 3, 32
    yield "transport-slot", 0x9405, empty, sm, incoming_p0, 7, 0, 32
    yield "contribution-slot", 0x9406, empty, sm, incoming_p0, 7, 0, 32
    yield "contribution-off-slot", 0x9406, empty, sm, incoming_p0, 7, 2, 32
    yield "control-receive", 0x9407, empty, sk, incoming_p0, 7, 0, 64
    yield "control-sender", 0x9408, empty, sk, incoming_p0, 7, 0, 64
    # Before any send, t_last_id is the bootstrap instance id (V2-SINK-006).
    yield "q8-initial", 0x9409, pattern(0xB0), pattern(0xC0), incoming_p0, 0, 0, 8
    yield "q8-after-send", 0x9409, pattern(0xB1), pattern(0xC0), incoming_p0, 0, 0, 8
    yield "large-content", 0x940A, empty, pattern(0xC1), pattern(0xE0), 0, 0, 32


def rejects(version):
    ctx = pattern(0x20)
    other_version = 0x0003 if version == 0x8004 else 0x8004
    yield "other-profile", kdf_info(other_version, 0x9403, ctx, 7, 0, 32)
    yield "retired-profile", kdf_info(0x0002, 0x9403, ctx, 7, 0, 32)
    for purpose in (0x0000, 0x940B, 0xFFFF):
        yield f"unknown-purpose-{purpose:04x}", kdf_info(version, purpose, ctx, 7, 0, 32)
    yield "zero-context", kdf_info(version, 0x9403, bytes(32), 7, 0, 32)
    for purpose, length in ((0x9403, 0), (0x9403, 31), (0x9403, 33),
                            (0x9407, 32), (0x9409, 64), (0x940A, 65535)):
        yield f"wrong-length-{purpose:04x}-{length}", kdf_info(version, purpose, ctx, 7, 0, length)
    valid = kdf_info(version, 0x9403, ctx, 7, 0, 32)
    yield "wrong-schema", valid[:10] + b"\x80\x01" + valid[12:]
    yield "wrong-frame", valid[:6] + b"\x00\x01" + valid[8:]
    yield "bad-body-length", valid[:12] + struct.pack(">I", 59) + valid[16:]
    yield "truncated", valid[:-1]
    yield "trailing-octet", valid + b"\x00"


def derived_columns(purpose, okm):
    if purpose in (0x9407, 0x9408):
        return okm[:32].hex(), okm[32:].hex(), "-"
    if purpose == 0x9409:
        return "-", "-", 30 + int.from_bytes(okm, "big") % 153
    return "-", "-", "-"


def render():
    output = io.StringIO()
    writer = csv.writer(output, delimiter="\t", lineterminator="\n")
    writer.writerow(("case", "profile", "result", "info_hex", "salt_hex", "ikm_hex",
                     "okm_hex", "ed25519_seed_hex", "ml_dsa_65_seed_hex", "q8_delay_days"))
    for profile, version in PROFILES.items():
        for name, purpose, salt, ikm, context, a, b, length in cases():
            info = kdf_info(version, purpose, context, a, b, length)
            okm = hkdf(salt, ikm, info, length)
            writer.writerow((name, profile, "derive", info.hex(), salt.hex() or "-", ikm.hex(),
                             okm.hex(), *derived_columns(purpose, okm)))
        for name, info in rejects(version):
            writer.writerow((name, profile, "reject_info", info.hex(), "-", "-", "-", "-", "-", "-"))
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
