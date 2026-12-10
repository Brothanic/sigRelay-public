"""Cross-check the checks workflow's literal global toolchain pins without a YAML dependency."""

import os
import re

from . import common, flutter, go, tomlmini


def workflow_usage(lines):
    """Guard the reviewed install syntax, not arbitrary YAML or shell programs.

    Only the reviewed PUB_CACHE write may use GITHUB_ENV; toolchain pin
    writes, multiline writes and aliases remain forbidden.
    """
    download = 'curl -sSfL -o go.tgz "https://go.dev/dl/go${GO_VERSION}.linux-amd64.tar.gz"'
    checksum = 'echo "${GO_SHA256}  go.tgz" | sha256sum -c -'
    unpack = 'tar -xzf go.tgz -C "$RUNNER_TEMP"'
    go_commands = (download, checksum, unpack)
    counts = dict.fromkeys(go_commands, 0)
    # Each named multi-tool install step must retain the complete Go sequence,
    # even if a replacement changes both the URL host and archive filename.
    blocks = re.split(r"(?m)^\s*- name: ", "".join(lines))
    for block in blocks[1:]:
        if block.splitlines()[0] == "Install pinned tools":
            commands = [line.strip() for line in block.splitlines()[1:]]
            if tuple(cmd for cmd in commands if cmd in counts) != go_commands:
                raise ValueError("install step must download, verify and unpack the pinned Go archive in order")
    cache_write = 'echo "PUB_CACHE=$PUB_CACHE" >> "$GITHUB_ENV"'
    flutter_commands = (
        'export PUB_CACHE="$RUNNER_TEMP/pub-cache"',
        cache_write,
        'curl -sSfL -o flutter.tar.xz "https://storage.googleapis.com/flutter_infra_release/releases/stable/linux/flutter_linux_${FLUTTER_VERSION}-stable.tar.xz"',
        'echo "${FLUTTER_SHA256}  flutter.tar.xz" | sha256sum -c -',
        'tar -xJf flutter.tar.xz -C "$RUNNER_TEMP"',
        'echo "$RUNNER_TEMP/flutter/bin" >> "$GITHUB_PATH"',
    )
    installs = [b for b in blocks[1:] if b.splitlines()[0] == "Install pinned Flutter"]
    if len(installs) != 2:
        raise ValueError("Fast and Full require pinned Flutter installs")
    jobs = dict(re.findall(r"(?ms)^  (fast|full|long):\n(.*?)(?=^  [a-z]+:|\Z)", "".join(lines)))
    for job in ('fast', 'full', 'long'):
        body = jobs.get(job, '')
        provision = body.find('- name: Provision qualified PostgreSQL')
        tier = body.find('- name: ' + job.title() + ' tier')
        identify = body.find('- name: Identify qualified PostgreSQL build')
        required = (
            'sudo apt-get install -y --no-install-recommends build-essential bison flex pkg-config ca-certificates',
            'path: target/gates/cache/postgres/engines/${{ steps.pg-engine.outputs.key }}',
            "key: pg-${{ runner.os }}-${{ runner.arch }}-${{ env.POSTGRES_VERSION }}-${{ env.POSTGRES_SHA256 }}-${{ hashFiles('relay/postgres/build.py', 'gates/postgres-pin.toml') }}-${{ steps.pg-engine.outputs.key }}",
            'run: python3 relay/postgres/build.py',
            'id: pg-engine',
            'run: key=$(python3 -B relay/postgres/build.py key) && echo "key=$key" >> "$GITHUB_OUTPUT"',
        )
        apt = body.find('- name: Install PostgreSQL build dependencies')
        cache = body.find('- name: Cache qualified PostgreSQL build')
        if (not (0 <= apt < body.find(required[0]) < identify < body.find(required[4])
                 < body.find(required[5]) < cache < body.find(required[1]) < provision < tier)
                or any(body.count(cmd) != 1 for cmd in required)):
            raise ValueError("each tier must provision the pinned PostgreSQL build before tests")
    for job in ('fast', 'full'):
        body = jobs.get(job, '')
        install = body.find('- name: Install pinned Flutter')
        tier = body.find('- name: ' + job.title() + ' tier')
        if install < 0 or tier < install or body.count('- name: Install pinned Flutter') != 1:
            raise ValueError("each tier must install Flutter before execution")
    for block in installs:
        commands = [line.strip() for line in block.splitlines()[1:]]
        if any(commands.count(cmd) != 1 for cmd in flutter_commands):
            raise ValueError("Flutter install must verify official archive")
        if [commands.index(cmd) for cmd in flutter_commands] != sorted(commands.index(cmd) for cmd in flutter_commands):
            raise ValueError("Flutter checksum must precede extraction")
    if sum(line.strip() == cache_write for line in lines) != 2:
        raise ValueError("only Flutter installs may persist PUB_CACHE")
    for line in lines:
        text = line.strip()
        if not text or text.startswith("#"):
            continue
        if ("GITHUB_ENV" in text and text != cache_write) or re.search(r"\b(?:GO_VERSION|GO_SHA256|RUST_TOOLCHAIN|FLUTTER_VERSION|FLUTTER_SHA256|POSTGRES_VERSION|POSTGRES_SHA256)\s*=", text):
            raise ValueError("workflow cannot replace toolchain pins")
        if "go.tgz" in text or "go.dev/dl/" in text:
            if text not in counts:
                raise ValueError("Go install must use the reviewed pinned commands")
            counts[text] += 1
    if len(set(counts.values())) != 1:
        raise ValueError("Go download, checksum and unpack commands must match")


def workflow_pins():
    """Read only global env literals; missing, duplicate or nonliteral pins fail closed.

    This deliberately accepts the workflow's small current mapping format, not YAML
    generally: changing that format requires updating this reviewed check as well.
    Job/step env overrides of these pins are refused rather than silently ignored.
    """
    wanted = {"GO_VERSION", "GO_SHA256", "RUST_TOOLCHAIN", "FLUTTER_VERSION", "FLUTTER_SHA256", "POSTGRES_VERSION", "POSTGRES_SHA256"}
    pins, in_env, env_sections = {}, False, 0
    env_lines = []
    with open(os.path.join(common.ROOT, ".github/workflows/checks.yml"), encoding="utf-8") as handle:
        lines = handle.readlines()
        workflow_usage(lines)
        for line in lines:
            if line.lstrip().startswith("#"):
                continue
            if line.strip() and not line.lstrip().startswith("#") and not line[0].isspace():
                in_env = line.rstrip() == "env:"
                env_sections += int(in_env)
            if in_env:
                env_lines.append(line)
            key = re.search(r"\b(GO_VERSION|GO_SHA256|RUST_TOOLCHAIN|FLUTTER_VERSION|FLUTTER_SHA256|POSTGRES_VERSION|POSTGRES_SHA256)\s*:", line)
            if not key:
                continue
            literal = re.fullmatch(r'  ([A-Z0-9_]+): [\'"]([0-9a-f.]+)[\'"]\s*(?:#.*)?\n?', line)
            if not in_env or not literal or literal[1] != key[1] or key[1] in pins:
                raise ValueError("workflow pins must be unique global literals")
            pins[key[1]] = literal[2]
    # Check the whole mapping so folded/multiline expressions are covered too.
    for expression in re.findall(r"\$\{\{(.*?)\}\}", ''.join(env_lines), re.DOTALL):
        expression = re.sub(r"'(?:[^']|'')*'", "''", expression)
        for token in re.finditer(r"(?<![\w.])([A-Za-z_][A-Za-z_0-9]*)", expression):
            if expression[token.end():].lstrip().startswith('('):
                continue  # function call, not a context
            if token[1] not in {'github', 'secrets', 'inputs', 'vars', 'true', 'false', 'null'}:
                raise ValueError("unavailable context in workflow env")
    if pins.keys() != wanted or env_sections != 1:
        raise ValueError("workflow toolchain pins missing")
    return pins


def check():
    try:
        pins = workflow_pins()
        pin = go.load_pin()
        flutter_pin = flutter.load_pin()
        postgres_pin = tomlmini.load(os.path.join(common.GATES, "postgres-pin.toml"))
        rust = tomlmini.load(os.path.join(common.ROOT, "rust-toolchain.toml")).get("toolchain", {}).get("channel")
        expected = {"GO_VERSION": pin["version"], "GO_SHA256": pin["linux_sha256"], "RUST_TOOLCHAIN": rust,
                    "FLUTTER_VERSION": flutter_pin["version"], "FLUTTER_SHA256": flutter_pin["linux_sha256"],
                    "POSTGRES_VERSION": postgres_pin["version"], "POSTGRES_SHA256": postgres_pin["sha256"]}
        problems = [key + " differs from canonical toolchain pin" for key in sorted(expected)
                    if not expected[key] or pins[key] != expected[key]]
    except (OSError, ValueError, KeyError):
        problems = ["workflow or canonical toolchain pins missing or invalid"]
    return common.Result("ci:toolchain-pins", "fail" if problems else "pass",
                         "; ".join(problems) if problems else "workflow toolchain pins match", {"problems": problems})
