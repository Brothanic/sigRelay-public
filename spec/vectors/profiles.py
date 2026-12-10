"""Independent public tuple vectors from spec/v2.md V2-VER-001/002.

No Rust source, build output or encoder is read. Run with --check in gates.
"""
import hashlib
from pathlib import Path
import struct
import sys

ROOT = Path(__file__).resolve().parents[2]
DEST = ROOT / "test-vectors" / "profiles"


def vectors():
    rows = [("V2_DEV_1", (1, 2, 0x8000, 1), "REJECT")]
    for label, version in (("V2_DEV_2", 0x0003), ("V2_DEV_2_PROTO", 0x8004)):
        rows.append((label, (1, version, 0x8003, 1), label))
        for field, values in ((0, (0, 2, 0x8001)), (1, (0, 1, 2)),
                              (2, (0, 0x8000, 0x8001, 0x8002)), (3, (0, 2))):
            for value in values:
                fields = [1, version, 0x8003, 1]
                fields[field] = value
                rows.append((f"{label}_bad_{field}_{value}", fields, "REJECT"))
    return "".join(f"{label}\t{struct.pack('>4H', *fields).hex()}\t{accepted}\n"
                   for label, fields, accepted in rows).encode()


def main():
    data = vectors()
    outputs = {"tuples.tsv": data,
               "SHA384SUMS": (hashlib.sha384(data).hexdigest() + "  tuples.tsv\n").encode()}
    if sys.argv[1:] == ["--check"]:
        return 0 if all((DEST / name).read_bytes() == value
                        for name, value in outputs.items()) else 1
    if sys.argv[1:]:
        raise SystemExit("usage: profiles.py [--check]")
    for name, value in outputs.items():
        (DEST / name).write_bytes(value)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
