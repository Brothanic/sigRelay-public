#!/usr/bin/env python3
"""Record canonical `.2` lifecycle source and evidence inventories."""

from __future__ import annotations

import hashlib
import importlib.util
import json
from pathlib import Path
import stat


HERE = Path(__file__).resolve().parent
VENDOR = HERE.parent
SOURCE = VENDOR / "source"
PHASE = "consumer_aware_lifecycle_successor"


def canonical(value: object) -> bytes:
    return json.dumps(value, sort_keys=True, separators=(",", ":")).encode("utf-8") + b"\n"


def pretty(value: object) -> bytes:
    return json.dumps(value, indent=2, sort_keys=True).encode("utf-8") + b"\n"


def digest(data: bytes, algorithm: str) -> str:
    return hashlib.new(algorithm, data).hexdigest()


def evidence_row(path: Path) -> dict[str, object]:
    relative = path.relative_to(VENDOR).as_posix()
    if path.is_symlink() or not path.is_file():
        raise SystemExit(f"record refuses non-regular evidence path: {relative}")
    mode = stat.S_IMODE(path.stat().st_mode)
    if mode & 0o111:
        raise SystemExit(f"record refuses executable evidence path: {relative}")
    data = path.read_bytes()
    binary = path.suffix == ".crate"
    if not binary and b"\r" in data:
        raise SystemExit(f"record refuses CRLF evidence path: {relative}")
    return {
        "binary": binary,
        "git_mode": "100644",
        "path": relative,
        "sha256": digest(data, "sha256"),
        "sha384": digest(data, "sha384"),
        "size": len(data),
    }


def main() -> None:
    spec = importlib.util.spec_from_file_location("sigrelay_mldsa_lifecycle_verify", HERE / "verify.py")
    if spec is None or spec.loader is None:
        raise SystemExit("cannot load lifecycle verifier")
    verifier = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(verifier)
    verifier.verify_frozen_source_relation()
    _, successor_rust_census = verifier.rust_census(
        SOURCE, "MLD11_ALGORITHM_SOURCE_DRIFT"
    )

    prior = json.loads((HERE / "PATCHED_TREE.json").read_text(encoding="utf-8"))
    source_rows = verifier.inventory(SOURCE, "MLD11_BASELINE_HASH_MISMATCH")
    patched = {
        "accepted_predecessor_source_tree_sha384": verifier.ACCEPTED_PREDECESSOR_SOURCE_TREE_SHA384,
        "accepted_rust_census_sha384": verifier.ACCEPTED_RUST_CENSUS_SHA384,
        "claim": prior["claim"],
        "development_only_not_deliverable": True,
        "nonclaims": prior["nonclaims"],
        "phase": PHASE,
        "schema": 1,
        "sigrelay_security_hardening_applied": True,
        "source_inventory": source_rows,
        "source_tree_sha384": verifier.tree_root(source_rows),
        "successor_rust_census_sha384": successor_rust_census,
    }
    (HERE / "PATCHED_TREE.json").write_bytes(pretty(patched))

    evidence_paths = [VENDOR / "README.md"]
    evidence_paths.extend(
        path
        for path in HERE.rglob("*")
        if path.is_file() and path.name != "EVIDENCE.json"
    )
    evidence = {
        "development_only_not_deliverable": True,
        "files": [evidence_row(path) for path in sorted(evidence_paths, key=lambda item: item.relative_to(VENDOR).as_posix().encode())],
        "phase": PHASE,
        "schema": 1,
        "self_git_mode": "100644",
    }
    evidence["self_payload_sha384"] = digest(canonical(evidence), "sha384")
    (HERE / "EVIDENCE.json").write_bytes(pretty(evidence))
    print(
        "recorded lifecycle evidence "
        f"source_tree_sha384={patched['source_tree_sha384']} "
        f"evidence_payload_sha384={evidence['self_payload_sha384']}"
    )


if __name__ == "__main__":
    main()
