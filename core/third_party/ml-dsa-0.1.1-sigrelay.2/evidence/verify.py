#!/usr/bin/env python3
"""Fail-closed verifier for the development-only patched ml-dsa source."""

from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import re
import shutil
import stat
import subprocess
import tarfile
import tempfile
from typing import Any

try:
    import tomllib
except ModuleNotFoundError:  # Python 3.9/3.10 compatibility on the macOS gate host.
    try:
        from pip._vendor import tomli as tomllib
    except ModuleNotFoundError as exc:
        raise SystemExit(
            "MLD11_CARGO_TOML_PARSER_MISSING: Python tomllib/tomli unavailable"
        ) from exc


EVIDENCE = Path(__file__).resolve().parent
VENDOR = EVIDENCE.parent
SOURCE = VENDOR / "source"
PREDECESSOR_SOURCE = VENDOR.parent / "ml-dsa-0.1.1-sigrelay.1/source"
NATIVE = VENDOR.parents[1]
REPO = NATIVE.parents[1]

ARCHIVE_SHA256 = "add6b9d92e496f16f4526d68ff29da1483aba4b119baeab8bed3b9e3544a6f3d"
ARCHIVE_SHA384 = (
    "eb5b9e93e108ba174846fcd9f4686444ed94406ba05648dee3f0314739c523ef"
    "57d7dddd1003eccaad70c3e07dbe0e21"
)
PR1386_SHA256 = "6fb0a69187b1e1a1d2dfb23a06471906f56f8ad01f84810e78f69ea46d6201a5"
PR1386_SHA384 = (
    "6eafe16775b0a3ff242cd8ab409609ab0de9f81f1a186a9e36b77adf67c92cab"
    "530ad7c3dd93c581d06547855e72364f"
)
VCS_COMMIT = "f75d5b829948988f18d9463f286805fb9410bcdd"
UPSTREAM_ROOT_TREE = "258e9eb981636596a4d951045e0c4c55f93e4873"
UPSTREAM_SUBTREE = "c00dfe409c49416c1c7859a1175a27fc27afbe73"
ALGEBRA_BLOB = "e9c918ddd6b7f68bd73a9fe50f0471ab9fa45d94"
SAMPLING_BLOB = "8983eb8870bb2a18c0b53b4a0a146ef0a0a6a732"
LIFECYCLE_PHASE = "consumer_aware_lifecycle_successor"
DOWNSTREAM_VERSION = "0.1.1-sigrelay.2"
SOURCE_ONLY = "source-only"
INTEGRATED_CORE = "integrated-core"
ACCEPTED_PREDECESSOR_SOURCE_TREE_SHA384 = (
    "9e6a5157bcd6bc0064e84b7afbfa36f951c4af6a5e9a533372928ace4f00e5b7"
    "5af9e5ea9ca94f031b748f9efe7d8cbd"
)
ACCEPTED_RUST_CENSUS_SHA384 = (
    "4690e0f2325e4dd33d2d02f91fe717cdaeac2a4317be00ab3bbac81be6c218f1"
    "ec7ec1e649eaad0689037e61eeaac675"
)
CORE_PACKAGE_NAME = "sigrelay-v2dev-application-suite-core"
SOURCE_ONLY_DEPENDENCY = (
    'ml-dsa = { version = "=0.1.1", default-features = false, '
    'features = ["alloc", "zeroize"] }'
)

DEPENDENCY_KINDS = ("dependencies", "dev-dependencies", "build-dependencies")
CONTROLLED_ENV_PASSTHROUGH = (
    "APPDATA",
    "COMSPEC",
    "LOCALAPPDATA",
    "PATH",
    "SYSTEMROOT",
    "TMPDIR",
    "PATHEXT",
)
CARGO_ENVIRONMENT_CLAIM = {
    "ambient_overrides": "CARGO_*, RUSTUP_*, RUSTC, RUSTC_WRAPPER, RUSTC_WORKSPACE_WRAPPER, RUSTFLAGS, RUSTDOCFLAGS, HOME, and USERPROFILE are not inherited",
    "cargo_config": "no config or config.toml is permitted in Cargo's native-workspace ancestor/default-home discovery surface or below native",
    "cargo_home": "the platform-default .cargo directory is used only for its existing offline package cache after config absence is proved",
    "network": "cargo is invoked with --locked, --offline, and CARGO_NET_OFFLINE=true",
    "scope": "the verifier proves resolution identity only in this sanitized environment; it does not claim arbitrary caller environments are safe",
}
GIT_ATTRIBUTE_CLAIM = {
    "actual_files": "effective git check-attr results are class-checked for every actual .2 file",
    "classes": "regular text is LF, the retained crate is binary, the upstream patch keeps -blank-at-eol, and root/nested downstream patches use -whitespace",
    "future_paths": "synthetic root and nested future patch paths are checked",
    "negative_probe": "a later path-specific -text override for actual source/src/signing.rs must take effect and then be rejected",
}
INTEGRATED_CORE_DEPENDENCY = (
    'ml-dsa = { path = "../../third_party/ml-dsa-0.1.1-sigrelay.2/source", '
    'version = "=0.1.1-sigrelay.2", default-features = false, '
    'features = ["alloc", "rand_core", "zeroize"] }'
)


def fail(gate: str, detail: str) -> None:
    raise SystemExit(f"{gate}: {detail}")


def require(condition: bool, gate: str, detail: str) -> None:
    if not condition:
        fail(gate, detail)


def load_json(path: Path) -> dict[str, Any]:
    try:
        value = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, UnicodeError, json.JSONDecodeError) as exc:
        fail("MLD11_BASELINE_HASH_MISMATCH", f"cannot read {path.name}: {exc}")
    require(isinstance(value, dict), "MLD11_BASELINE_HASH_MISMATCH", f"{path.name} is not an object")
    return value


def digest_bytes(data: bytes, algorithm: str) -> str:
    return hashlib.new(algorithm, data).hexdigest()


def digest_file(path: Path, algorithm: str) -> str:
    hasher = hashlib.new(algorithm)
    try:
        with path.open("rb") as handle:
            for chunk in iter(lambda: handle.read(131072), b""):
                hasher.update(chunk)
    except OSError as exc:
        fail("MLD11_BASELINE_HASH_MISMATCH", f"cannot hash {path}: {exc}")
    return hasher.hexdigest()


def git_blob(data: bytes) -> str:
    return hashlib.sha1(b"blob " + str(len(data)).encode("ascii") + b"\0" + data).hexdigest()


def inventory(root: Path, gate: str) -> list[dict[str, Any]]:
    rows: list[dict[str, Any]] = []
    for path in sorted(root.rglob("*"), key=lambda item: item.relative_to(root).as_posix().encode()):
        relative = path.relative_to(root).as_posix()
        require(not path.is_symlink(), gate, f"symlink forbidden: {relative}")
        if path.is_dir():
            continue
        file_stat = path.stat()
        require(stat.S_ISREG(file_stat.st_mode), gate, f"non-regular entry forbidden: {relative}")
        mode = stat.S_IMODE(file_stat.st_mode)
        require(mode & 0o111 == 0, gate, f"executable forbidden: {relative}")
        data = path.read_bytes()
        rows.append(
            {
                "path": relative,
                "git_mode": "100644",
                "size": len(data),
                "sha256": digest_bytes(data, "sha256"),
                "sha384": digest_bytes(data, "sha384"),
                "git_blob_sha1": git_blob(data),
                "line_endings": "lf-only" if b"\r" not in data else "contains-cr",
            }
        )
    return rows


def verify_exact_paths(root: Path, expected_paths: set[str], gate: str) -> None:
    actual_paths = {
        path.relative_to(root).as_posix()
        for path in root.rglob("*")
        if path.is_file() or path.is_symlink()
    }
    require(actual_paths == expected_paths, gate, "undeclared or missing file")


def expect_rejection(action: Any, detail: str) -> None:
    rejected = False
    try:
        action()
    except SystemExit:
        rejected = True
    require(rejected, "MLD11_BASELINE_HASH_MISMATCH", detail)


def verify_portable_git_mode_model() -> None:
    with tempfile.TemporaryDirectory(prefix="sigrelay-mldsa-mode-model-") as temporary:
        root = Path(temporary)

        valid = root / "valid"
        valid.mkdir()
        payload = valid / "payload"
        payload.write_bytes(b"portable mode model\n")
        payload.chmod(0o600)
        rows = inventory(valid, "MLD11_BASELINE_HASH_MISMATCH")
        require(
            len(rows) == 1 and rows[0].get("git_mode") == "100644",
            "MLD11_BASELINE_HASH_MISMATCH",
            "restrictive regular non-executable mode was not canonicalized",
        )

        executable = root / "executable"
        executable.mkdir()
        executable_payload = executable / "payload"
        executable_payload.write_bytes(b"forbidden executable\n")
        executable_payload.chmod(0o700)
        expect_rejection(
            lambda: inventory(executable, "MLD11_BASELINE_HASH_MISMATCH"),
            "executable tamper was accepted",
        )

        symlink = root / "symlink"
        symlink.mkdir()
        symlink_payload = symlink / "payload"
        symlink_payload.write_bytes(b"symlink target\n")
        (symlink / "alias").symlink_to(symlink_payload)
        expect_rejection(
            lambda: inventory(symlink, "MLD11_BASELINE_HASH_MISMATCH"),
            "symlink tamper was accepted",
        )

        unknown = root / "unknown"
        unknown.mkdir()
        (unknown / "payload").write_bytes(b"declared\n")
        (unknown / "extra").write_bytes(b"undeclared\n")
        expect_rejection(
            lambda: verify_exact_paths(unknown, {"payload"}, "MLD11_BASELINE_HASH_MISMATCH"),
            "undeclared-file tamper was accepted",
        )


def tree_root(rows: list[dict[str, Any]]) -> str:
    hasher = hashlib.sha384()
    for row in rows:
        hasher.update(json.dumps(row, sort_keys=True, separators=(",", ":")).encode("utf-8"))
        hasher.update(b"\n")
    return hasher.hexdigest()


def rust_census(root: Path, gate: str) -> tuple[dict[str, bytes], str]:
    rows: dict[str, bytes] = {}
    for path in root.rglob("*.rs"):
        relative = path.relative_to(root).as_posix()
        require(not path.is_symlink(), gate, f"Rust census symlink forbidden: {relative}")
        try:
            file_stat = path.stat()
        except OSError as exc:
            fail(gate, f"cannot stat Rust census path {relative}: {exc}")
        require(stat.S_ISREG(file_stat.st_mode), gate, f"Rust census path is not regular: {relative}")
        require(relative not in rows, gate, f"duplicate Rust census path: {relative}")
        rows[relative] = path.read_bytes()
    return rows, rust_census_digest(rows)


def rust_census_digest(rows: dict[str, bytes]) -> str:
    hasher = hashlib.sha384()
    for relative in sorted(rows):
        hasher.update(relative.encode("utf-8"))
        hasher.update(b"\0")
        hasher.update(rows[relative])
    return hasher.hexdigest()


def verify_frozen_source_relation() -> None:
    predecessor_rows = inventory(PREDECESSOR_SOURCE, "MLD11_PREDECESSOR_DRIFT")
    require(
        tree_root(predecessor_rows) == ACCEPTED_PREDECESSOR_SOURCE_TREE_SHA384,
        "MLD11_PREDECESSOR_DRIFT",
        "accepted .1 source tree root drift",
    )
    predecessor_manifest = load_json(PREDECESSOR_SOURCE.parent / "evidence/PATCHED_TREE.json")
    require(
        predecessor_manifest.get("source_tree_sha384")
        == ACCEPTED_PREDECESSOR_SOURCE_TREE_SHA384
        and predecessor_manifest.get("source_inventory") == predecessor_rows,
        "MLD11_PREDECESSOR_DRIFT",
        "accepted .1 source inventory record drift",
    )
    predecessor_rust, predecessor_census = rust_census(
        PREDECESSOR_SOURCE, "MLD11_PREDECESSOR_DRIFT"
    )
    successor_rust, successor_census = rust_census(SOURCE, "MLD11_ALGORITHM_SOURCE_DRIFT")
    require(
        predecessor_census == ACCEPTED_RUST_CENSUS_SHA384,
        "MLD11_PREDECESSOR_DRIFT",
        "accepted .1 recursive Rust census drift",
    )
    require(
        successor_census == ACCEPTED_RUST_CENSUS_SHA384,
        "MLD11_ALGORITHM_SOURCE_DRIFT",
        "lifecycle successor recursive Rust census drift",
    )
    require(
        successor_rust == predecessor_rust,
        "MLD11_ALGORITHM_SOURCE_DRIFT",
        "lifecycle successor Rust source differs from accepted .1",
    )


def verify_frozen_pin_negative_probes() -> None:
    predecessor_rows = inventory(PREDECESSOR_SOURCE, "MLD11_PREDECESSOR_DRIFT")
    altered_inventory = [dict(row) for row in predecessor_rows]
    altered_inventory[0]["sha384"] = "0" * 96
    expect_rejection(
        lambda: require(
            tree_root(altered_inventory) == ACCEPTED_PREDECESSOR_SOURCE_TREE_SHA384,
            "MLD11_PREDECESSOR_DRIFT",
            "altered predecessor inventory accepted",
        ),
        "predecessor tree-pin tamper probe was accepted",
    )
    predecessor_rust, _ = rust_census(PREDECESSOR_SOURCE, "MLD11_PREDECESSOR_DRIFT")
    altered_rust = dict(predecessor_rust)
    first_path = sorted(altered_rust)[0]
    altered_rust[first_path] += b"\n"
    expect_rejection(
        lambda: require(
            rust_census_digest(altered_rust) == ACCEPTED_RUST_CENSUS_SHA384,
            "MLD11_ALGORITHM_SOURCE_DRIFT",
            "altered Rust census accepted",
        ),
        "Rust-census tamper probe was accepted",
    )


def parse_toml(path: Path, gate: str) -> dict[str, Any]:
    try:
        value = tomllib.loads(path.read_text(encoding="utf-8"))
    except (OSError, UnicodeError, tomllib.TOMLDecodeError) as exc:
        fail(gate, f"cannot parse Cargo TOML {path}: {exc}")
    require(isinstance(value, dict), gate, f"Cargo TOML is not a table: {path}")
    return value


def cargo_lock_packages(path: Path, gate: str) -> list[dict[str, Any]]:
    document = parse_toml(path, gate)
    packages = document.get("package")
    require(isinstance(packages, list), gate, f"Cargo lock package list missing: {path}")
    require(all(isinstance(package, dict) for package in packages), gate, f"invalid Cargo lock package entry: {path}")
    return packages


def exact_locked_package(
    packages: list[dict[str, Any]], name: str, version: str, gate: str
) -> dict[str, Any]:
    matches = [
        package
        for package in packages
        if package.get("name") == name and package.get("version") == version
    ]
    require(len(matches) == 1, gate, f"locked package mismatch: {name} {version}")
    return matches[0]


def locked_dependency_names(package: dict[str, Any], gate: str) -> set[str]:
    dependencies = package.get("dependencies", [])
    require(isinstance(dependencies, list), gate, "locked dependency list is invalid")
    require(all(isinstance(dependency, str) for dependency in dependencies), gate, "locked dependency entry is invalid")
    return {dependency.split(" ", 1)[0] for dependency in dependencies}


def dependency_package(alias: str, specification: Any, gate: str) -> str:
    require(
        isinstance(specification, (str, dict)),
        gate,
        f"unsupported dependency declaration for {alias}",
    )
    if isinstance(specification, dict):
        package = specification.get("package", alias)
        require(isinstance(package, str), gate, f"dependency package name is invalid: {alias}")
        return package
    return alias


def dependency_declarations(
    documents: list[tuple[Path, dict[str, Any]]], gate: str
) -> list[dict[str, Any]]:
    declarations: list[dict[str, Any]] = []

    def collect(
        manifest: Path,
        table: Any,
        kind: str,
        target: str | None,
    ) -> None:
        if table is None:
            return
        require(isinstance(table, dict), gate, f"invalid {kind} table in {manifest}")
        for alias, specification in table.items():
            if dependency_package(alias, specification, gate) == "ml-dsa":
                declarations.append(
                    {
                        "alias": alias,
                        "kind": kind,
                        "manifest": manifest,
                        "specification": specification,
                        "target": target,
                    }
                )

    for manifest, document in documents:
        require(
            "patch" not in document and "replace" not in document,
            gate,
            f"[patch] or [replace] forbidden in native manifest: {manifest}",
        )
        for kind in DEPENDENCY_KINDS:
            collect(manifest, document.get(kind), kind, None)
        workspace = document.get("workspace")
        if workspace is not None:
            require(isinstance(workspace, dict), gate, f"invalid workspace table: {manifest}")
            collect(manifest, workspace.get("dependencies"), "workspace.dependencies", None)
        targets = document.get("target")
        if targets is not None:
            require(isinstance(targets, dict), gate, f"invalid target table: {manifest}")
            for target, target_document in targets.items():
                require(
                    isinstance(target_document, dict),
                    gate,
                    f"invalid target dependency table in {manifest}: {target}",
                )
                for kind in DEPENDENCY_KINDS:
                    collect(manifest, target_document.get(kind), kind, str(target))
    return declarations


def validate_dependency_declarations(
    documents: list[tuple[Path, dict[str, Any]]], consumer_state: str
) -> None:
    gate = "MLD11_CONSUMER_STATE_DRIFT"
    declarations = dependency_declarations(documents, gate)
    core_manifest = (NATIVE / "crates/core/Cargo.toml").resolve()
    require(len(declarations) == 1, gate, "native tree must declare ml-dsa exactly once")
    declaration = declarations[0]
    require(
        declaration["manifest"].resolve() == core_manifest
        and declaration["kind"] == "dependencies"
        and declaration["target"] is None
        and declaration["alias"] == "ml-dsa",
        gate,
        "ml-dsa must be one unconditional, unrenamed, normal core dependency",
    )
    specification = declaration["specification"]
    require(isinstance(specification, dict), gate, "core ml-dsa dependency must use a TOML table")
    require(
        "package" not in specification
        and specification.get("optional", False) is False,
        gate,
        "core ml-dsa dependency must be unrenamed and non-optional",
    )
    if consumer_state == SOURCE_ONLY:
        require(
            set(specification) == {"version", "default-features", "features"}
            and specification.get("version") == "=0.1.1"
            and specification.get("default-features") is False
            and specification.get("features") == ["alloc", "zeroize"],
            gate,
            "source-only core ml-dsa declaration drift",
        )
    else:
        expected_path = "../../third_party/ml-dsa-0.1.1-sigrelay.2/source"
        declared_path = specification.get("path")
        require(
            set(specification) == {"path", "version", "default-features", "features"}
            and declared_path == expected_path
            and (core_manifest.parent / str(declared_path)).resolve() == SOURCE.resolve()
            and specification.get("version") == f"={DOWNSTREAM_VERSION}"
            and specification.get("default-features") is False
            and specification.get("features") == ["alloc", "rand_core", "zeroize"],
            gate,
            "integrated-core ml-dsa declaration drift",
        )


def native_manifest_documents() -> list[tuple[Path, dict[str, Any]]]:
    manifests = sorted(
        (
            path
            for path in NATIVE.rglob("Cargo.toml")
            if "target" not in path.relative_to(NATIVE).parts
        ),
        key=lambda path: path.relative_to(NATIVE).as_posix().encode(),
    )
    return [
        (path, parse_toml(path, "MLD11_CONSUMER_STATE_DRIFT"))
        for path in manifests
    ]


def verify_structural_dependency_negative_probes() -> None:
    core = (NATIVE / "crates/core/Cargo.toml").resolve()
    other = (NATIVE / "crates/ffi/Cargo.toml").resolve()
    valid = tomllib.loads(
        '[dependencies]\nml-dsa = { version = "=0.1.1", default-features = false, '
        'features = ["alloc", "zeroize"] }\n'
    )
    probes = {
        "target dependency": tomllib.loads(
            '[target.\'cfg(unix)\'.dependencies]\nml-dsa = "=0.1.1"\n'
        ),
        "development dependency": tomllib.loads('[dev-dependencies]\nml-dsa = "=0.1.1"\n'),
        "build dependency": tomllib.loads('[build-dependencies]\nml-dsa = "=0.1.1"\n'),
        "workspace alias": tomllib.loads(
            '[workspace.dependencies]\npq = { package = "ml-dsa", version = "=0.1.1" }\n'
        ),
        "renamed dependency": tomllib.loads(
            '[dependencies]\npq = { package = "ml-dsa", version = "=0.1.1" }\n'
        ),
        "optional dependency": tomllib.loads(
            '[dependencies]\nml-dsa = { version = "=0.1.1", optional = true }\n'
        ),
        "patch table": tomllib.loads('[patch.crates-io]\nexample = { path = "local" }\n'),
        "replace table": tomllib.loads('[replace]\n"example:1.0.0" = { path = "local" }\n'),
    }
    for detail, document in probes.items():
        expect_rejection(
            lambda document=document: validate_dependency_declarations([(core, document)], SOURCE_ONLY),
            f"{detail} structural probe was accepted",
        )
    expect_rejection(
        lambda: validate_dependency_declarations([(core, valid), (other, valid)], SOURCE_ONLY),
        "duplicate direct consumer structural probe was accepted",
    )


def relevant_cargo_config_paths() -> list[Path]:
    paths: set[Path] = set()
    for ancestor in (NATIVE, *NATIVE.parents):
        paths.add(ancestor / ".cargo/config")
        paths.add(ancestor / ".cargo/config.toml")
    default_cargo_home = platform_default_cargo_home()
    paths.add(default_cargo_home / "config")
    paths.add(default_cargo_home / "config.toml")
    for cargo_directory in NATIVE.rglob(".cargo"):
        if cargo_directory.is_dir():
            paths.add(cargo_directory / "config")
            paths.add(cargo_directory / "config.toml")
    return sorted(paths, key=lambda path: str(path).encode())


def platform_default_cargo_home() -> Path:
    return platform_user_home() / ".cargo"


def platform_user_home() -> Path:
    if os.name == "posix":
        try:
            import pwd

            return Path(pwd.getpwuid(os.getuid()).pw_dir)
        except (ImportError, KeyError, OSError):
            pass
    return Path.home()


def verify_controlled_cargo_configuration() -> None:
    require_no_cargo_configs(relevant_cargo_config_paths())


def require_no_cargo_configs(paths: list[Path]) -> None:
    present = [str(path) for path in paths if path.exists()]
    require(
        not present,
        "MLD11_CARGO_ENVIRONMENT_DRIFT",
        f"Cargo configuration is forbidden in the controlled discovery surface: {present}",
    )


def verify_cargo_config_negative_probes() -> None:
    with tempfile.TemporaryDirectory(prefix="sigrelay-mldsa-cargo-config-probe-") as temporary:
        root = Path(temporary)
        source_replacement = root / "source-replacement.toml"
        source_replacement.write_text(
            '[source.crates-io]\nreplace-with = "vendored"\n', encoding="utf-8"
        )
        expect_rejection(
            lambda: require_no_cargo_configs([source_replacement]),
            "Cargo source-replacement config probe was accepted",
        )
        config_environment = root / "environment.toml"
        config_environment.write_text(
            '[env]\nRUSTC_WRAPPER = "/forbidden/wrapper"\n', encoding="utf-8"
        )
        expect_rejection(
            lambda: require_no_cargo_configs([config_environment]),
            "Cargo config environment-escape probe was accepted",
        )


def controlled_cargo_environment(
    target: Path, source_environment: dict[str, str] | None = None
) -> dict[str, str]:
    source = os.environ if source_environment is None else source_environment
    environment = {
        name: source[name]
        for name in CONTROLLED_ENV_PASSTHROUGH
        if name in source
    }
    user_home = platform_user_home().resolve()
    environment["HOME"] = str(user_home)
    environment["RUSTUP_HOME"] = str(user_home / ".rustup")
    if os.name == "nt":
        environment["USERPROFILE"] = str(user_home)
    environment["CARGO_HOME"] = str(platform_default_cargo_home().resolve())
    environment["CARGO_NET_OFFLINE"] = "true"
    environment["CARGO_TARGET_DIR"] = str(target.resolve())
    environment["CARGO_TERM_COLOR"] = "never"
    return environment


def verify_controlled_environment_negative_probe() -> None:
    poisoned = {
        "HOME": "/forbidden/home",
        "PATH": os.environ.get("PATH", ""),
        "CARGO_HOME": "/forbidden/cargo-home",
        "CARGO_SOURCE_CRATES_IO_REPLACE_WITH": "evil",
        "CARGO_REGISTRIES_CRATES_IO_INDEX": "https://invalid.example/index",
        "RUSTC_WRAPPER": "/forbidden/wrapper",
        "RUSTFLAGS": "--cfg forbidden",
        "RUSTUP_HOME": "/forbidden/rustup-home",
    }
    controlled = controlled_cargo_environment(Path(tempfile.gettempdir()) / "sigrelay-target", poisoned)
    require(
        controlled.get("CARGO_SOURCE_CRATES_IO_REPLACE_WITH") is None
        and controlled.get("CARGO_REGISTRIES_CRATES_IO_INDEX") is None
        and controlled.get("RUSTC_WRAPPER") is None
        and controlled.get("RUSTFLAGS") is None
        and controlled.get("CARGO_HOME") != poisoned["CARGO_HOME"]
        and controlled.get("HOME") != poisoned["HOME"]
        and controlled.get("RUSTUP_HOME") != poisoned["RUSTUP_HOME"],
        "MLD11_CARGO_ENVIRONMENT_DRIFT",
        "ambient Cargo/compiler escape survived environment sanitization",
    )


def cargo_executable(environment: dict[str, str]) -> str:
    executable = shutil.which("cargo", path=environment.get("PATH"))
    require(executable is not None, "MLD11_CARGO_ENVIRONMENT_DRIFT", "cargo unavailable")
    return str(Path(executable).absolute())


def effective_git_attributes(
    paths: list[str], repository: Path = REPO
) -> dict[str, dict[str, str]]:
    attributes = ("text", "eol", "binary", "diff", "merge", "whitespace")
    payload = b"".join(path.encode("utf-8") + b"\0" for path in paths)
    try:
        result = subprocess.run(
            ["git", "check-attr", "-z", "--stdin", *attributes],
            cwd=repository,
            input=payload,
            check=False,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
        )
    except OSError as exc:
        fail("MLD11_GIT_ATTRIBUTE_DRIFT", f"git check-attr unavailable: {exc}")
    require(
        result.returncode == 0,
        "MLD11_GIT_ATTRIBUTE_DRIFT",
        f"git check-attr failed: {result.stderr.decode('utf-8', errors='replace').strip()}",
    )
    fields = result.stdout.split(b"\0")
    require(fields and fields[-1] == b"", "MLD11_GIT_ATTRIBUTE_DRIFT", "unterminated check-attr output")
    fields.pop()
    require(len(fields) % 3 == 0, "MLD11_GIT_ATTRIBUTE_DRIFT", "malformed check-attr output")
    resolved: dict[str, dict[str, str]] = {path: {} for path in paths}
    for index in range(0, len(fields), 3):
        path, attribute, value = (
            field.decode("utf-8", errors="strict") for field in fields[index : index + 3]
        )
        require(path in resolved, "MLD11_GIT_ATTRIBUTE_DRIFT", f"unexpected check-attr path: {path}")
        resolved[path][attribute] = value
    require(
        all(set(values) == set(attributes) for values in resolved.values()),
        "MLD11_GIT_ATTRIBUTE_DRIFT",
        "incomplete check-attr result",
    )
    return resolved


def expected_git_attributes(path: str) -> dict[str, str]:
    base = PurePosixPath(
        "native/v2_dev_application_suite/third_party/ml-dsa-0.1.1-sigrelay.2"
    )
    candidate = PurePosixPath(path)
    try:
        relative = candidate.relative_to(base)
    except ValueError:
        fail("MLD11_GIT_ATTRIBUTE_DRIFT", f"attribute path escapes `.2`: {path}")
    expected = {
        "binary": "unspecified",
        "diff": "unspecified",
        "eol": "lf",
        "merge": "unspecified",
        "text": "set",
        "whitespace": "unspecified",
    }
    if relative == PurePosixPath("evidence/ml-dsa-0.1.1.crate"):
        expected.update(
            {
                "binary": "set",
                "diff": "unset",
                "merge": "unset",
                "text": "unset",
            }
        )
    elif relative == PurePosixPath("evidence/upstream-pr-1386.patch"):
        expected["whitespace"] = "-blank-at-eol"
    elif (
        relative.suffix == ".patch"
        and relative.parent
        in (PurePosixPath("evidence"), PurePosixPath("evidence/patches"))
    ):
        expected["whitespace"] = "unset"
    return expected


def validate_effective_git_attributes(resolved: dict[str, dict[str, str]]) -> None:
    expected = {path: expected_git_attributes(path) for path in resolved}
    require(resolved == expected, "MLD11_GIT_ATTRIBUTE_DRIFT", "effective Git attributes drift")


def verify_git_attributes() -> None:
    attribute_path = REPO / ".gitattributes"
    lines = attribute_path.read_text(encoding="utf-8").splitlines()
    base = "/native/v2_dev_application_suite/third_party/ml-dsa-0.1.1-sigrelay.2"
    required_lines = (
        f"{base}/** text eol=lf",
        f"{base}/evidence/*.crate binary",
        f"{base}/evidence/*.patch -whitespace",
        f"{base}/evidence/patches/*.patch -whitespace",
        f"{base}/evidence/upstream-pr-1386.patch whitespace=-blank-at-eol",
    )
    require(
        all(lines.count(line) == 1 for line in required_lines),
        "MLD11_GIT_ATTRIBUTE_DRIFT",
        "required `.2` Git attribute rule missing or duplicated",
    )
    require(
        lines.index(required_lines[4]) > lines.index(required_lines[2]),
        "MLD11_GIT_ATTRIBUTE_DRIFT",
        "exact upstream patch rule must follow the root patch rule",
    )
    paths = sorted(
        {
            path.relative_to(REPO).as_posix()
            for path in VENDOR.rglob("*")
            if path.is_file() or path.is_symlink()
        }
    )
    base_without_leading_slash = base.removeprefix("/")
    future_paths = (
        f"{base_without_leading_slash}/evidence/future-lifecycle.patch",
        f"{base_without_leading_slash}/evidence/patches/future-lifecycle.patch",
    )
    require(
        not any(path in paths for path in future_paths),
        "MLD11_GIT_ATTRIBUTE_DRIFT",
        "synthetic future patch probe collides with an actual file",
    )
    paths.extend(future_paths)
    resolved = effective_git_attributes(paths)
    validate_effective_git_attributes(resolved)
    poisoned = {path: dict(values) for path, values in resolved.items()}
    poisoned[future_paths[-1]]["whitespace"] = "tab-in-indent"
    expect_rejection(
        lambda: validate_effective_git_attributes(poisoned),
        "later Git-attribute override probe was accepted",
    )

    signing_path = f"{base_without_leading_slash}/source/src/signing.rs"
    require(signing_path in paths, "MLD11_GIT_ATTRIBUTE_DRIFT", "signing.rs probe path missing")
    with tempfile.TemporaryDirectory(prefix="sigrelay-mldsa-attribute-override-") as temporary:
        repository = Path(temporary)
        init = subprocess.run(
            ["git", "init", "--quiet"],
            cwd=repository,
            check=False,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
        )
        require(
            init.returncode == 0,
            "MLD11_GIT_ATTRIBUTE_DRIFT",
            f"temporary Git repository initialization failed: {init.stderr.decode('utf-8', errors='replace').strip()}",
        )
        signing_probe = repository / signing_path
        signing_probe.parent.mkdir(parents=True)
        signing_probe.write_bytes((SOURCE / "src/signing.rs").read_bytes())
        override = f"/{signing_path} -text\n".encode("utf-8")
        (repository / ".gitattributes").write_bytes(attribute_path.read_bytes() + override)
        overridden = effective_git_attributes(paths, repository)
        require(
            overridden[signing_path].get("text") == "unset",
            "MLD11_GIT_ATTRIBUTE_DRIFT",
            "path-specific signing.rs override probe did not take effect",
        )
        expect_rejection(
            lambda: validate_effective_git_attributes(overridden),
            "real algorithm-file Git-attribute override probe was accepted",
        )


def verify_archive_shape(archive: Path, destination: Path) -> Path:
    try:
        with tarfile.open(archive, "r:gz") as opened:
            members = opened.getmembers()
            require(members, "MLD11_BASELINE_HASH_MISMATCH", "archive is empty")
            for member in members:
                path = PurePosixPath(member.name)
                require(
                    not path.is_absolute()
                    and ".." not in path.parts
                    and path.parts
                    and path.parts[0] == "ml-dsa-0.1.1",
                    "MLD11_BASELINE_HASH_MISMATCH",
                    f"unsafe or wrong archive path: {member.name}",
                )
                require(member.isfile() or member.isdir(), "MLD11_BASELINE_HASH_MISMATCH", f"special archive entry: {member.name}")
                if member.isfile():
                    require(member.mode & 0o111 == 0, "MLD11_BASELINE_HASH_MISMATCH", f"executable archive entry: {member.name}")
            try:
                opened.extractall(destination, filter="data")
            except TypeError:
                opened.extractall(destination)
    except (OSError, tarfile.TarError) as exc:
        fail("MLD11_BASELINE_HASH_MISMATCH", f"cannot extract archive: {exc}")
    root = destination / "ml-dsa-0.1.1"
    require(root.is_dir(), "MLD11_BASELINE_HASH_MISMATCH", "archive root missing")
    return root


def apply_patch(root: Path, patch: Path, strip: int) -> None:
    previous_umask = os.umask(0o022)
    try:
        result = subprocess.run(
            ["patch", f"-p{strip}", "--batch", "--forward", "-F", "0", "-V", "none", "--input", str(patch)],
            cwd=root,
            check=False,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            text=True,
        )
    except OSError as exc:
        fail("MLD11_CT_1386_MISSING", f"patch tool unavailable: {exc}")
    finally:
        os.umask(previous_umask)
    require(result.returncode == 0, "MLD11_CT_1386_MISSING", result.stdout.strip())


def verify_locked_resolution(root: Path, target: Path) -> None:
    gate = "MLD11_TRANSITIVE_FEATURE_DRIFT"
    packages = cargo_lock_packages(root / "Cargo.lock", gate)
    ml_dsa = exact_locked_package(packages, "ml-dsa", DOWNSTREAM_VERSION, gate)
    require(
        "source" not in ml_dsa and "checksum" not in ml_dsa,
        gate,
        "downstream ml-dsa must be path-local",
    )
    require("zeroize" in locked_dependency_names(ml_dsa, gate), gate, "ml-dsa zeroize edge missing")
    shake = exact_locked_package(packages, "shake", "0.1.0", gate)
    require(
        {"digest", "sponge-cursor"}.issubset(locked_dependency_names(shake, gate)),
        gate,
        "shake dependency resolution missing",
    )
    digest = exact_locked_package(packages, "digest", "0.11.3", gate)
    require(
        {"block-buffer", "crypto-common", "zeroize"}.issubset(
            locked_dependency_names(digest, gate)
        ),
        gate,
        "digest zeroize resolution missing",
    )
    require(
        "zeroize"
        in locked_dependency_names(
            exact_locked_package(packages, "block-buffer", "0.12.1", gate), gate
        ),
        gate,
        "block-buffer zeroize resolution missing",
    )
    require(
        "zeroize"
        in locked_dependency_names(
            exact_locked_package(packages, "sponge-cursor", "0.1.0", gate), gate
        ),
        gate,
        "sponge-cursor zeroize resolution missing",
    )

    environment = controlled_cargo_environment(target)
    cargo = cargo_executable(environment)
    commands = [
        [
            cargo,
            "metadata",
            "--locked",
            "--offline",
            "--no-deps",
            "--no-default-features",
            "--features",
            "alloc,rand_core,zeroize",
            "--format-version",
            "1",
        ],
        [
            cargo,
            "check",
            "--locked",
            "--offline",
            "--no-default-features",
            "--features",
            "alloc,rand_core,zeroize",
            "--lib",
        ],
        [
            cargo,
            "check",
            "--locked",
            "--offline",
            "--no-default-features",
            "--features",
            "alloc,rand_core",
            "--lib",
        ],
    ]
    metadata: dict[str, Any] | None = None
    for command in commands:
        try:
            result = subprocess.run(
                command,
                cwd=root,
                env=environment,
                check=False,
                stdout=subprocess.PIPE,
                stderr=subprocess.PIPE,
                text=True,
            )
        except OSError as exc:
            fail("MLD11_TRANSITIVE_FEATURE_DRIFT", f"cargo unavailable: {exc}")
        require(
            result.returncode == 0,
            "MLD11_TRANSITIVE_FEATURE_DRIFT",
            f"locked/offline gate failed ({' '.join(command)}): "
            f"{result.stdout.strip()} {result.stderr.strip()}",
        )
        if command[1] == "metadata":
            try:
                metadata = json.loads(result.stdout)
            except json.JSONDecodeError as exc:
                fail("MLD11_TRANSITIVE_FEATURE_DRIFT", f"cargo metadata JSON invalid: {exc}")

    require(metadata is not None, "MLD11_TRANSITIVE_FEATURE_DRIFT", "cargo metadata missing")
    metadata_packages = [item for item in metadata.get("packages", []) if item.get("name") == "ml-dsa"]
    require(
        len(metadata_packages) == 1
        and metadata_packages[0].get("version") == DOWNSTREAM_VERSION
        and metadata_packages[0].get("source") is None,
        "MLD11_TRANSITIVE_FEATURE_DRIFT",
        "cargo metadata downstream identity drift",
    )


def verify_consumer_state(consumer_state: str) -> None:
    validate_dependency_declarations(native_manifest_documents(), consumer_state)
    with tempfile.TemporaryDirectory(prefix="sigrelay-mldsa-consumer-cargo-") as temporary:
        verify_consumer_resolution(consumer_state, Path(temporary))


def verify_consumer_resolution(consumer_state: str, temporary: Path) -> None:
    environment = controlled_cargo_environment(temporary / "target")
    cargo = cargo_executable(environment)
    try:
        metadata_result = subprocess.run(
            [cargo, "metadata", "--locked", "--offline", "--format-version", "1"],
            cwd=NATIVE,
            env=environment,
            check=False,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
        )
    except OSError as exc:
        fail("MLD11_CONSUMER_STATE_DRIFT", f"cargo unavailable: {exc}")
    require(
        metadata_result.returncode == 0,
        "MLD11_CONSUMER_STATE_DRIFT",
        f"locked/offline consumer metadata failed: {metadata_result.stderr.strip()}",
    )
    try:
        metadata = json.loads(metadata_result.stdout)
    except json.JSONDecodeError as exc:
        fail("MLD11_CONSUMER_STATE_DRIFT", f"consumer metadata JSON invalid: {exc}")

    ml_dsa_packages = [package for package in metadata.get("packages", []) if package.get("name") == "ml-dsa"]
    require(
        len(ml_dsa_packages) == 1,
        "MLD11_CONSUMER_STATE_DRIFT",
        "consumer graph must resolve exactly one ml-dsa package",
    )
    ml_dsa_package = ml_dsa_packages[0]
    expected_version = "0.1.1" if consumer_state == SOURCE_ONLY else DOWNSTREAM_VERSION
    expected_source = (
        "registry+https://github.com/rust-lang/crates.io-index"
        if consumer_state == SOURCE_ONLY
        else None
    )
    require(
        ml_dsa_package.get("version") == expected_version
        and ml_dsa_package.get("source") == expected_source,
        "MLD11_CONSUMER_STATE_DRIFT",
        "resolved ml-dsa version/source does not match explicit consumer state",
    )
    if consumer_state == INTEGRATED_CORE:
        package_id = str(ml_dsa_package.get("id"))
        require(
            Path(str(ml_dsa_package.get("manifest_path"))).resolve()
            == (SOURCE / "Cargo.toml").resolve()
            and package_id.startswith("path+file://")
            and package_id.endswith(f"#ml-dsa@{DOWNSTREAM_VERSION}"),
            "MLD11_CONSUMER_STATE_DRIFT",
            "integrated ml-dsa physical package identity drift",
        )
    else:
        require(
            str(ml_dsa_package.get("id")).startswith(f"{expected_source}#")
            and str(ml_dsa_package.get("id")).endswith("#ml-dsa@0.1.1"),
            "MLD11_CONSUMER_STATE_DRIFT",
            "source-only registry package identity drift",
        )

    direct_consumers: list[dict[str, Any]] = []
    for package in metadata.get("packages", []):
        for dependency in package.get("dependencies", []):
            if dependency.get("name") == "ml-dsa":
                direct_consumers.append({"package": package, "dependency": dependency})
    require(
        len(direct_consumers) == 1
        and direct_consumers[0]["package"].get("name")
        == CORE_PACKAGE_NAME
        and Path(str(direct_consumers[0]["package"].get("manifest_path"))).resolve()
        == (NATIVE / "crates/core/Cargo.toml").resolve(),
        "MLD11_CONSUMER_STATE_DRIFT",
        "native core must be the only direct ml-dsa consumer",
    )
    direct = direct_consumers[0]["dependency"]
    expected_features = (
        ["alloc", "zeroize"]
        if consumer_state == SOURCE_ONLY
        else ["alloc", "rand_core", "zeroize"]
    )
    require(
        direct.get("req") == f"={expected_version}"
        and direct.get("uses_default_features") is False
        and direct.get("features") == expected_features,
        "MLD11_CONSUMER_STATE_DRIFT",
        "direct ml-dsa requirement/features drift",
    )
    require(
        direct.get("kind") is None
        and direct.get("target") is None
        and direct.get("rename") is None
        and direct.get("optional") is False,
        "MLD11_CONSUMER_STATE_DRIFT",
        "direct ml-dsa kind/target/rename/optional drift",
    )
    expected_path = None if consumer_state == SOURCE_ONLY else str(SOURCE.resolve())
    actual_path = direct.get("path")
    if actual_path is not None:
        actual_path = str(Path(str(actual_path)).resolve())
    require(
        actual_path == expected_path,
        "MLD11_CONSUMER_STATE_DRIFT",
        "direct ml-dsa dependency path drift",
    )

    root_packages = cargo_lock_packages(
        NATIVE / "Cargo.lock", "MLD11_CONSUMER_STATE_DRIFT"
    )
    ml_dsa_blocks = [package for package in root_packages if package.get("name") == "ml-dsa"]
    require(
        len(ml_dsa_blocks) == 1,
        "MLD11_CONSUMER_STATE_DRIFT",
        "native lock must contain exactly one ml-dsa package",
    )
    lock_package = ml_dsa_blocks[0]
    require(
        lock_package.get("version") == expected_version,
        "MLD11_CONSUMER_STATE_DRIFT",
        "native lock ml-dsa version drift",
    )
    if consumer_state == SOURCE_ONLY:
        require(
            lock_package.get("source") == expected_source
            and lock_package.get("checksum") == ARCHIVE_SHA256
            and "rand_core"
            not in locked_dependency_names(lock_package, "MLD11_CONSUMER_STATE_DRIFT"),
            "MLD11_CONSUMER_STATE_DRIFT",
            "source-only native lock identity drift",
        )
    else:
        require(
            "source" not in lock_package
            and "checksum" not in lock_package
            and "rand_core"
            in locked_dependency_names(lock_package, "MLD11_CONSUMER_STATE_DRIFT"),
            "MLD11_CONSUMER_STATE_DRIFT",
            "integrated native lock identity drift",
        )

    try:
        tree_result = subprocess.run(
            [
                cargo,
                "tree",
                "-p",
                CORE_PACKAGE_NAME,
                "--edges",
                "normal,build",
                "--prefix",
                "none",
                "--format",
                "{p}|{f}",
                "--no-dedupe",
                "--locked",
                "--offline",
            ],
            cwd=NATIVE,
            env=environment,
            check=False,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
        )
    except OSError as exc:
        fail("MLD11_CONSUMER_STATE_DRIFT", f"cargo tree unavailable: {exc}")
    require(
        tree_result.returncode == 0,
        "MLD11_CONSUMER_STATE_DRIFT",
        f"locked/offline consumer tree failed: {tree_result.stderr.strip()}",
    )
    feature_rows: dict[tuple[str, str], set[str]] = {}
    for line in tree_result.stdout.splitlines():
        match = re.match(r"^([A-Za-z0-9_-]+) v([^ |]+)(?: \([^)]*\))?\|([^ ]*)$", line)
        require(match is not None, "MLD11_CONSUMER_STATE_DRIFT", f"unrecognized cargo tree row: {line}")
        name, version, feature_text = match.groups()
        feature_rows.setdefault((name, version), set()).update(filter(None, feature_text.split(",")))
    require(
        feature_rows.get(("ml-dsa", expected_version)) == set(expected_features),
        "MLD11_CONSUMER_STATE_DRIFT",
        "resolved ml-dsa feature drift",
    )
    signature_features = feature_rows.get(("signature", "3.0.0"), set())
    require(
        ("rand_core" in signature_features) == (consumer_state == INTEGRATED_CORE),
        "MLD11_CONSUMER_STATE_DRIFT",
        "signature/rand_core consumer-state drift",
    )


def verify_evidence_inventory(manifest: dict[str, Any], source_rows: list[dict[str, Any]]) -> None:
    require(manifest.get("schema") == 1, "MLD11_BASELINE_HASH_MISMATCH", "evidence schema drift")
    require(
        manifest.get("self_git_mode") == "100644",
        "MLD11_BASELINE_HASH_MISMATCH",
        "evidence-manifest Git mode drift",
    )
    require(
        manifest.get("phase") == LIFECYCLE_PHASE,
        "MLD11_BASELINE_HASH_MISMATCH",
        "evidence phase drift",
    )
    payload = dict(manifest)
    recorded_payload_hash = payload.pop("self_payload_sha384", None)
    payload_bytes = json.dumps(payload, sort_keys=True, separators=(",", ":")).encode("utf-8") + b"\n"
    require(
        recorded_payload_hash == digest_bytes(payload_bytes, "sha384"),
        "MLD11_BASELINE_HASH_MISMATCH",
        "EVIDENCE.json self payload mismatch",
    )
    manifest_path = EVIDENCE / "EVIDENCE.json"
    require(not manifest_path.is_symlink(), "MLD11_BASELINE_HASH_MISMATCH", "evidence manifest symlink forbidden")
    manifest_stat = manifest_path.stat()
    require(
        stat.S_ISREG(manifest_stat.st_mode) and stat.S_IMODE(manifest_stat.st_mode) & 0o111 == 0,
        "MLD11_BASELINE_HASH_MISMATCH",
        "evidence manifest must be regular non-executable",
    )
    expected_rendering = json.dumps(manifest, indent=2, sort_keys=True).encode("utf-8") + b"\n"
    require(
        manifest_path.read_bytes() == expected_rendering,
        "MLD11_BASELINE_HASH_MISMATCH",
        "EVIDENCE.json noncanonical bytes",
    )
    evidence_rows = manifest.get("files")
    require(isinstance(evidence_rows, list), "MLD11_BASELINE_HASH_MISMATCH", "evidence file inventory missing")
    expected_paths = {row["path"] for row in evidence_rows}
    expected_paths.update(f"source/{row['path']}" for row in source_rows)
    expected_paths.add("evidence/EVIDENCE.json")
    verify_exact_paths(VENDOR, expected_paths, "MLD11_BASELINE_HASH_MISMATCH")
    for row in evidence_rows:
        path = VENDOR / row["path"]
        require(not path.is_symlink(), "MLD11_BASELINE_HASH_MISMATCH", f"bad evidence file: {row['path']}")
        file_stat = path.stat()
        require(stat.S_ISREG(file_stat.st_mode), "MLD11_BASELINE_HASH_MISMATCH", f"bad evidence file: {row['path']}")
        mode = stat.S_IMODE(file_stat.st_mode)
        require(
            row.get("git_mode") == "100644" and mode & 0o111 == 0,
            "MLD11_BASELINE_HASH_MISMATCH",
            f"Git mode or executable-bit drift: {row['path']}",
        )
        data = path.read_bytes()
        require(len(data) == row["size"], "MLD11_BASELINE_HASH_MISMATCH", f"size drift: {row['path']}")
        require(digest_bytes(data, "sha256") == row["sha256"], "MLD11_BASELINE_HASH_MISMATCH", f"SHA-256 drift: {row['path']}")
        require(digest_bytes(data, "sha384") == row["sha384"], "MLD11_BASELINE_HASH_MISMATCH", f"SHA-384 drift: {row['path']}")
        if not row.get("binary", False):
            require(b"\r" not in data, "MLD11_BASELINE_HASH_MISMATCH", f"line-ending drift: {row['path']}")


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--consumer-state",
        required=True,
        choices=(SOURCE_ONLY, INTEGRATED_CORE),
        help="exact native consumer state to verify; this is validation, not transition authority",
    )
    args = parser.parse_args()
    verify_portable_git_mode_model()
    verify_frozen_source_relation()
    verify_frozen_pin_negative_probes()
    verify_structural_dependency_negative_probes()
    verify_controlled_cargo_configuration()
    verify_cargo_config_negative_probes()
    verify_controlled_environment_negative_probe()
    verify_git_attributes()
    baseline = load_json(EVIDENCE / "BASELINE.json")
    series = load_json(EVIDENCE / "PATCH_SERIES.json")
    scaffold = load_json(EVIDENCE / "SCAFFOLD_TREE.json")
    patched = load_json(EVIDENCE / "PATCHED_TREE.json")
    lifecycle = load_json(EVIDENCE / "CONSUMER_LIFECYCLE.json")
    evidence_manifest = load_json(EVIDENCE / "EVIDENCE.json")

    archive = EVIDENCE / "ml-dsa-0.1.1.crate"
    official_patch = EVIDENCE / "upstream-pr-1386.patch"
    require(digest_file(archive, "sha256") == ARCHIVE_SHA256, "MLD11_BASELINE_HASH_MISMATCH", "archive SHA-256")
    require(digest_file(archive, "sha384") == ARCHIVE_SHA384, "MLD11_BASELINE_HASH_MISMATCH", "archive SHA-384")
    require(digest_file(official_patch, "sha256") == PR1386_SHA256, "MLD11_CT_1386_MISSING", "PR 1386 SHA-256")
    require(digest_file(official_patch, "sha384") == PR1386_SHA384, "MLD11_CT_1386_MISSING", "PR 1386 SHA-384")

    require(baseline.get("archive", {}).get("sha256") == ARCHIVE_SHA256, "MLD11_BASELINE_HASH_MISMATCH", "baseline archive metadata")
    require(baseline.get("archive", {}).get("sha384") == ARCHIVE_SHA384, "MLD11_BASELINE_HASH_MISMATCH", "baseline archive metadata")
    vcs = baseline.get("embedded_vcs", {})
    require(vcs.get("commit") == VCS_COMMIT, "MLD11_BASELINE_HASH_MISMATCH", "embedded VCS commit")
    require(vcs.get("verified_upstream_root_tree") == UPSTREAM_ROOT_TREE, "MLD11_BASELINE_HASH_MISMATCH", "upstream root tree")
    require(vcs.get("verified_upstream_ml_dsa_subtree") == UPSTREAM_SUBTREE, "MLD11_BASELINE_HASH_MISMATCH", "upstream ml-dsa subtree")
    require(series.get("phase") == LIFECYCLE_PHASE, "MLD11_CT_1386_MISSING", "patch-series phase")
    require(series.get("sigrelay_security_hardening_applied") is True, "MLD11_CT_1386_MISSING", "hardening state")
    require(
        series.get("consumer_state_assertion") == "explicit_verifier_input"
        and series.get("consumer_transition_authorized") is False,
        "MLD11_CT_1386_MISSING",
        "consumer lifecycle model drift",
    )
    require(series.get("upstream_contact") == "NOT_CONTACTED", "MLD11_CT_1386_MISSING", "upstream-contact state")
    require(
        lifecycle
        == {
            "accepted_predecessor_source_tree_sha384": ACCEPTED_PREDECESSOR_SOURCE_TREE_SHA384,
            "accepted_rust_census_sha384": ACCEPTED_RUST_CENSUS_SHA384,
            "cargo_verification_environment": CARGO_ENVIRONMENT_CLAIM,
            "consumer_state_not_embedded_in_source_evidence": True,
            "consumer_transition_authorized": False,
            "development_only_not_deliverable": True,
            "git_attribute_verification": GIT_ATTRIBUTE_CLAIM,
            "integrated_core_dependency": INTEGRATED_CORE_DEPENDENCY,
            "integration_requires_separate_review": True,
            "phase": LIFECYCLE_PHASE,
            "schema": 1,
            "source_only_dependency": SOURCE_ONLY_DEPENDENCY,
            "states": [SOURCE_ONLY, INTEGRATED_CORE],
        },
        "MLD11_CONSUMER_STATE_DRIFT",
        "consumer lifecycle contract drift",
    )

    ordered = series.get("ordered_patches")
    require(
        isinstance(ordered, list)
        and [item.get("order") for item in ordered] == [1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
        "MLD11_CT_1386_MISSING",
        "patch order",
    )
    require(ordered[0].get("sha256") == PR1386_SHA256 and ordered[0].get("sha384") == PR1386_SHA384, "MLD11_CT_1386_MISSING", "PR patch manifest")
    terminal_effect = ordered[8].get("effect", {})
    require(
        terminal_effect.get("complete_nonce_blocks_only") is True
        and terminal_effect.get("randomized_exhaustion_is_opaque_and_fallible") is True
        and terminal_effect.get("randomized_nonce_overflow_or_reuse") is False,
        "MLD11_EXHAUSTION_PANIC",
        "terminal nonce-bound patch manifest",
    )
    lifecycle_effect = ordered[9].get("effect", {})
    require(
        lifecycle_effect.get("package_version") == DOWNSTREAM_VERSION
        and lifecycle_effect.get("algorithm_rust_bytes_changed") is False
        and lifecycle_effect.get("consumer_state_assertion") == "explicit_verifier_input"
        and lifecycle_effect.get("accepted_predecessor_source_tree_sha384")
        == ACCEPTED_PREDECESSOR_SOURCE_TREE_SHA384
        and lifecycle_effect.get("accepted_rust_census_sha384")
        == ACCEPTED_RUST_CENSUS_SHA384,
        "MLD11_CONSUMER_STATE_DRIFT",
        "lifecycle-successor patch manifest",
    )

    with tempfile.TemporaryDirectory(prefix="sigrelay-mldsa-verify-") as temporary:
        pristine = verify_archive_shape(archive, Path(temporary))
        pristine_rows = inventory(pristine, "MLD11_BASELINE_HASH_MISMATCH")
        require(pristine_rows == baseline.get("archive_source_inventory"), "MLD11_BASELINE_HASH_MISMATCH", "archive source inventory")
        require(tree_root(pristine_rows) == baseline.get("archive_source_tree_sha384"), "MLD11_BASELINE_HASH_MISMATCH", "archive source tree root")

        embedded = json.loads((pristine / ".cargo_vcs_info.json").read_text(encoding="utf-8"))
        require(embedded == {"git": {"sha1": VCS_COMMIT}, "path_in_vcs": "ml-dsa"}, "MLD11_BASELINE_HASH_MISMATCH", "embedded VCS bytes")
        for license_row in baseline.get("licenses", {}).get("files", []):
            license_path = pristine / license_row["path"]
            require(digest_file(license_path, "sha256") == license_row["sha256"], "MLD11_BASELINE_HASH_MISMATCH", f"license drift: {license_row['path']}")
            require((SOURCE / license_row["path"]).read_bytes() == license_path.read_bytes(), "MLD11_BASELINE_HASH_MISMATCH", f"retained license drift: {license_row['path']}")

        for index, item in enumerate(ordered):
            patch_path = EVIDENCE / item["file"]
            require(digest_file(patch_path, "sha256") == item["sha256"], "MLD11_CT_1386_MISSING", f"patch SHA-256: {item['file']}")
            require(digest_file(patch_path, "sha384") == item["sha384"], "MLD11_CT_1386_MISSING", f"patch SHA-384: {item['file']}")
            apply_patch(pristine, patch_path, int(item["strip"]))
            if index == 0:
                require(git_blob((pristine / "src/algebra.rs").read_bytes()) == ALGEBRA_BLOB, "MLD11_CT_1386_MISSING", "algebra backport blob")
                require(git_blob((pristine / "src/sampling.rs").read_bytes()) == SAMPLING_BLOB, "MLD11_CT_1386_MISSING", "sampling backport blob")
            if index == 2:
                scaffold_rows = inventory(pristine, "MLD11_BASELINE_HASH_MISMATCH")
                require(
                    scaffold_rows == scaffold.get("source_inventory"),
                    "MLD11_BASELINE_HASH_MISMATCH",
                    "historical scaffold inventory",
                )
                require(
                    tree_root(scaffold_rows) == scaffold.get("source_tree_sha384"),
                    "MLD11_BASELINE_HASH_MISMATCH",
                    "historical scaffold root",
                )

        reconstructed_rows = inventory(pristine, "MLD11_BASELINE_HASH_MISMATCH")
        source_rows = inventory(SOURCE, "MLD11_BASELINE_HASH_MISMATCH")
        _, reconstructed_rust_census = rust_census(
            pristine, "MLD11_ALGORITHM_SOURCE_DRIFT"
        )
        require(
            reconstructed_rust_census == ACCEPTED_RUST_CENSUS_SHA384,
            "MLD11_ALGORITHM_SOURCE_DRIFT",
            "reconstructed lifecycle successor Rust census drift",
        )
        expected_source_rows = patched.get("source_inventory")
        require(reconstructed_rows == expected_source_rows, "MLD11_BASELINE_HASH_MISMATCH", "reconstructed patched inventory")
        require(source_rows == expected_source_rows, "MLD11_BASELINE_HASH_MISMATCH", "checked-in patched inventory")
        require(tree_root(source_rows) == patched.get("source_tree_sha384"), "MLD11_BASELINE_HASH_MISMATCH", "patched tree root")
        verify_locked_resolution(pristine, Path(temporary) / "cargo-target")

    require(
        patched.get("phase") == LIFECYCLE_PHASE
        and patched.get("sigrelay_security_hardening_applied") is True
        and patched.get("development_only_not_deliverable") is True,
        "MLD11_FALSE_ERASURE_CLAIM",
        "patched-tree status drift",
    )
    require(
        patched.get("accepted_predecessor_source_tree_sha384")
        == ACCEPTED_PREDECESSOR_SOURCE_TREE_SHA384
        and patched.get("accepted_rust_census_sha384")
        == ACCEPTED_RUST_CENSUS_SHA384
        and patched.get("successor_rust_census_sha384")
        == ACCEPTED_RUST_CENSUS_SHA384,
        "MLD11_PREDECESSOR_DRIFT",
        "patched-tree predecessor/Rust pins drift",
    )
    allowed_delta = {
        "Cargo.toml",
        "Cargo.toml.orig",
        "Cargo.lock",
        "SIGRELAY-DOWNSTREAM.md",
        "src/hint.rs",
        "src/ntt.rs",
        "src/sampling.rs",
        "src/signing.rs",
    }
    scaffold_hashes = {row["path"]: row["sha384"] for row in scaffold["source_inventory"]}
    patched_hashes = {row["path"]: row["sha384"] for row in patched["source_inventory"]}
    changed_paths = {
        path for path, digest in patched_hashes.items() if scaffold_hashes.get(path) != digest
    }
    require(changed_paths == allowed_delta, "MLD11_BASELINE_HASH_MISMATCH", "source delta allowlist")

    manifest_text = (SOURCE / "Cargo.toml").read_text(encoding="utf-8")
    require(f'version = "{DOWNSTREAM_VERSION}"' in manifest_text, "MLD11_BASELINE_HASH_MISMATCH", "downstream version")
    require("publish = false" in manifest_text, "MLD11_BASELINE_HASH_MISMATCH", "publish=false")
    require(
        manifest_text.rstrip().endswith("[workspace]"),
        "MLD11_TRANSITIVE_FEATURE_DRIFT",
        "standalone lifecycle workspace boundary missing",
    )
    manifest_orig = (SOURCE / "Cargo.toml.orig").read_text(encoding="utf-8")
    require(
        '"shake/zeroize"' in manifest_text and '"shake/zeroize"' in manifest_orig,
        "MLD11_SHAKE_ZEROIZE_MISSING",
        "direct shake/zeroize feature edge",
    )
    signing = (SOURCE / "src/signing.rs").read_text(encoding="utf-8")
    require(
        "struct ScopedSecret" in signing
        and "Zeroizing<T>" in signing
        and "fn try_raw_sign_mu" in signing
        and "self.try_raw_sign_mu(&mu, &rnd, None)" in signing
        and "let mut seed = ScopedSecret::new(Seed::default())" in signing
        and "TryRng::try_fill_bytes(rng, &mut seed)?" in signing
        and "sigrelay_key_generation_partial_rng_failure_is_raii_cleaned" in signing,
        "MLD11_REJECTION_TEMP_ESCAPE",
        "secret-lifetime or fallible randomized core census",
    )
    randomized_start = signing.index("fn raw_sign_randomized")
    randomized_end = signing.index("pub fn sign_mu_randomized", randomized_start)
    randomized_source = signing[randomized_start:randomized_end]
    require(
        "try_raw_sign_mu" in randomized_source
        and ".raw_sign_mu(" not in randomized_source
        and "unreachable!" not in randomized_source
        and "panic!" not in randomized_source,
        "MLD11_EXHAUSTION_PANIC",
        "randomized call graph is not exclusively fallible",
    )
    require(
        "fn rejection_kappas(block_width: usize)" in signing
        and "u16::try_from(block_width)" in signing
        and "checked_sub(1)" in signing
        and "(0..=last_start).step_by(block_width)" in signing
        and "let kappas = rejection_kappas(P::L::USIZE)?;" in signing
        and "first_accepted(kappas" in signing
        and "sigrelay_terminal_nonce_blocks_are_complete_unique_and_fallible" in signing
        and "(0..u16::MAX).step_by(P::L::USIZE)" not in signing,
        "MLD11_EXHAUSTION_PANIC",
        "terminal nonce-block bound or fallible exhaustion census",
    )
    require(
        signing.count("all valid nonce") == 2,
        "MLD11_RANDOMIZED_API_DRIFT",
        "randomized public error documentation",
    )
    wrapper_start = signing.index("struct ScopedSecret")
    wrapper_end = signing.index("static FIRST_REJECTION_COUNT")
    require(
        "derive(Clone" not in signing[wrapper_start:wrapper_end]
        and "derive(Copy" not in signing[wrapper_start:wrapper_end]
        and "derive(Debug" not in signing[wrapper_start:wrapper_end],
        "MLD11_REJECTION_TEMP_ESCAPE",
        "secret wrapper derives forbidden traits",
    )
    root_notice = (VENDOR / "README.md").read_text(encoding="utf-8")
    source_notice = (SOURCE / "SIGRELAY-DOWNSTREAM.md").read_text(encoding="utf-8")
    for notice in (root_notice, source_notice):
        require(
            "DEVELOPMENT_ONLY_NOT_DELIVERABLE" in notice
            and "source-only" in notice
            and "integrated-core" in notice
            and "not authorization" in notice.lower(),
            "MLD11_FALSE_ERASURE_CLAIM",
            "development-only notice drift",
        )
    require(
        "compiler-generated moves" in source_notice
        and "does not prove erasure" in source_notice,
        "MLD11_FALSE_ERASURE_CLAIM",
        "required machine-level nonclaim missing",
    )

    verify_evidence_inventory(evidence_manifest, patched["source_inventory"])
    verify_consumer_state(args.consumer_state)
    print(
        "M8-023-B5-MLDSA-LIFECYCLE-VERIFY-002: PASS "
        f"consumer_state={args.consumer_state}"
    )


if __name__ == "__main__":
    main()
