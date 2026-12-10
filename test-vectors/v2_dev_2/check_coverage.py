"""Check the v2_dev_2 vector ledger and its SHA-384 manifest."""

import argparse
import csv
import hashlib
import json
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parent
REPO = ROOT.parents[1]
MANIFEST = ROOT / "SHA384SUMS"
RULE = re.compile(r"^\s*- `(V2-[A-Z]+-\d{3})`", re.MULTILINE)


def read_rows(name):
    with (ROOT / name).open(encoding="utf-8", newline="") as stream:
        return list(csv.DictReader(stream, delimiter="\t"))


def file_hashes():
    paths = sorted(path for path in ROOT.iterdir() if path != MANIFEST)
    if any(path.is_symlink() or not path.is_file() for path in paths):
        raise ValueError("vector directory must contain regular files only")
    return {
        path.name: hashlib.sha384(path.read_bytes()).hexdigest() for path in paths
    }


def spec_rules():
    spec = (REPO / "spec/v2.md").read_text(encoding="utf-8")
    normative = spec.split("## 1. Scope", 1)[1].split("## 21. Owner answers", 1)[0]
    declarations = list(RULE.finditer(normative))
    must = set()
    for index, match in enumerate(declarations):
        end = declarations[index + 1].start() if index + 1 < len(declarations) else len(normative)
        clause = normative[match.end():end].split("\n\n", 1)[0]
        if re.search(r"\bMUST\b", clause):
            must.add(match[1])
    return {match[1] for match in declarations}, must


def citations(rows, rules, label):
    for row in rows:
        invalid = set(row["rules"].split()) - rules
        if invalid:
            raise ValueError(f"{label}: nonexistent rule(s) {', '.join(sorted(invalid))}")


def check_coverage(hashes):
    rules, must = spec_rules()
    rows = read_rows("coverage.tsv")
    citations(rows, rules, "coverage.tsv")
    generated = set()
    for row in rows:
        if row["status"] not in {"planned", "pending", "generated"}:
            raise ValueError(f"unknown status for {row['item']}")
        if row["status"] == "generated":
            if row["file"] not in hashes:
                raise ValueError(f"missing vector file for {row['item']}")
            generated.update(row["rules"].split())
    print("Explicit MUST rules without a generated vector citation:")
    print("\n".join(sorted(must - generated)) or "(none)")


def check_regressions():
    source = json.loads((REPO / "docs/regression-catalogue.json").read_text(encoding="utf-8"))
    expected = {row["id"] for row in source["defects"]}
    expected.update(row["test"] for row in source["unknown_root_cause_failures"])
    rows = read_rows("regressions.tsv")
    ids = {row["catalogue_id"] for row in rows}
    if ids != expected or len(rows) != len(ids):
        raise ValueError("regressions.tsv must map each named defect and unresolved test once")
    rules, _ = spec_rules()
    citations(rows, rules, "regressions.tsv")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--check", action="store_true")
    mode.add_argument("--write-manifest", action="store_true")
    args = parser.parse_args()
    try:
        hashes = file_hashes()
        check_coverage(hashes)
        check_regressions()
        expected = "".join(f"{digest}  {name}\n" for name, digest in hashes.items())
        if args.check:
            if MANIFEST.read_bytes() != expected.encode("utf-8"):
                raise ValueError("SHA384SUMS differs from vector directory")
        else:
            MANIFEST.write_bytes(expected.encode("utf-8"))
    except (OSError, ValueError) as error:
        parser.exit(1, f"coverage check: {error}\n")


if __name__ == "__main__":
    main()
