"""Per-file stdin formatting, with a sequential memory/timeout watchdog (Python 3.9)."""

import ctypes
import datetime
import errno
import functools
import json
import math
import os
import re
import signal
import subprocess
import sys
import tempfile
import time

from . import common, deps, tomlmini

MEMORY_KIB = 2 * 1024 * 1024
TIMEOUT = 60.0
POLL_SECONDS = 0.05
RAW_LIMIT = 1024 * 1024


class FmtError(ValueError):
    """A fixed diagnostic safe for the structured gate record."""


class _RusageInfoV2(ctypes.Structure):
    # Darwin sys/resource.h: rusage_info_v2, 160 bytes; sizes are in bytes.
    _fields_ = [("ri_uuid", ctypes.c_uint8 * 16)] + [(name, ctypes.c_uint64) for name in (
        "ri_user_time", "ri_system_time", "ri_pkg_idle_wkups", "ri_interrupt_wkups",
        "ri_pageins", "ri_wired_size", "ri_resident_size", "ri_phys_footprint",
        "ri_proc_start_abstime", "ri_proc_exit_abstime", "ri_child_user_time",
        "ri_child_system_time", "ri_child_pkg_idle_wkups", "ri_child_interrupt_wkups",
        "ri_child_pageins", "ri_child_elapsed_abstime", "ri_diskio_bytesread", "ri_diskio_byteswritten")]


@functools.lru_cache(maxsize=1)
def _proc_pid_rusage():
    # Use the system library directly; discovery helpers can spawn subprocesses.
    try:
        fn = ctypes.CDLL("/usr/lib/libproc.dylib", use_errno=True).proc_pid_rusage
    except AttributeError:
        raise OSError("memory reading unavailable") from None
    fn.argtypes = [ctypes.c_int, ctypes.c_int, ctypes.c_void_p]
    fn.restype = ctypes.c_int
    return fn


def _rss(pid):
    """Memory in KiB, including compressed/swapped pages; fail closed if unavailable.

    Keep the historical _rss/peak_rss_kib names for record compatibility. None
    denotes an absent process or a Linux zombie without memory fields. The caller
    must confirm exit with poll() before accepting a missing reading.
    """
    if sys.platform == "darwin":
        info = _RusageInfoV2()
        ctypes.set_errno(0)
        result = _proc_pid_rusage()(pid, 2, ctypes.byref(info))  # RUSAGE_INFO_V2
        if result != 0:
            if ctypes.get_errno() == errno.ESRCH:
                return None
            raise OSError("memory reading unavailable")
        return (max(info.ri_resident_size, info.ri_phys_footprint) + 1023) // 1024
    if sys.platform.startswith("linux"):
        values = {}
        try:
            with open("/proc/%d/status" % pid, encoding="ascii") as status:
                for line in status:
                    if line.startswith(("VmRSS:", "VmSwap:")):
                        fields = line.split()
                        if (len(fields) != 3 or not fields[1].isdigit() or fields[2] != "kB" or
                                fields[0] in values):
                            raise ValueError("memory reading unavailable")
                        values[fields[0]] = int(fields[1])  # Linux kB means KiB here.
        except FileNotFoundError:
            return None
        if not values:
            return None
        if set(values) != {"VmRSS:", "VmSwap:"}:
            raise ValueError("memory reading unavailable")
        return values["VmRSS:"] + values["VmSwap:"]
    raise OSError("memory reading unavailable on this platform")


def _kill(proc):
    try:
        proc.kill()
    except ProcessLookupError:
        pass
    except PermissionError as denied:
        try:
            proc.wait(timeout=5)
        except subprocess.TimeoutExpired:
            raise denied from None
    try:
        os.killpg(proc.pid, signal.SIGKILL)
    except ProcessLookupError:
        pass
    except PermissionError as denied:
        # macOS can reject killpg while the SIGKILLed leader is still exiting:
        # the group has no signalable members, but waitpid(WNOHANG) is not ready.
        # Confirm and reap with a bounded wait rather than a single poll. A live
        # leader that cannot be reaped still fails; no signal retry is needed.
        try:
            proc.wait(timeout=5)
        except subprocess.TimeoutExpired:
            raise denied from None
        return
    proc.wait(timeout=5)


def _output(handle, raw, path):
    """Scan all output for diffs, but keep at most 1 MiB in memory/raw logs."""
    handle.seek(0)
    diff, nonempty, saved = False, False, bytearray()
    # Chunk scanning also bounds memory for a maliciously long output line.
    tail = b""
    for chunk in iter(lambda: handle.read(65536), b""):
        nonempty = True
        text = tail + chunk
        diff = diff or b"Diff in " in text or b"Diff at " in text
        tail = text[-16:]
        saved.extend(chunk[:max(0, RAW_LIMIT - len(saved))])
    if raw:
        name = common.sha384_bytes(path.encode())[:16]
        raw.save("rustfmt-%s.log" % name, bytes(saved))
    return diff, nonempty


def _config(path):
    """Select only a project config. Return its recorded path and exact validated bytes."""
    root = os.path.realpath(common.ROOT)
    absolute = os.path.abspath(os.path.join(root, path))
    if (absolute == root or os.path.commonpath((root, absolute)) != root or
            os.path.commonpath((root, os.path.realpath(absolute))) != root):
        raise FmtError("formatter input outside project")
    folder = os.path.dirname(absolute)
    while True:
        for name in (".rustfmt.toml", "rustfmt.toml"):
            candidate = os.path.join(folder, name)
            if not os.path.lexists(candidate):
                continue
            if os.path.islink(candidate):
                raise FmtError("formatter config must not be a symlink")
            with open(candidate, "rb") as handle:
                data = handle.read()
            try:
                config = tomlmini.loads(data.decode("utf-8"))
            except (ValueError, TypeError, AttributeError, IndexError, KeyError):
                raise FmtError("invalid or unsupported formatter config") from None
            # tomlmini deliberately does not decode quoted-key escapes. Reject such
            # keys so rustfmt cannot interpret an escaped spelling of a forbidden key.
            if any(not re.fullmatch(r"[A-Za-z0-9_-]+", key) for key in config):
                raise FmtError("invalid or unsupported formatter config key")
            if {"disable_all_formatting", "ignore"} & set(config):
                raise FmtError("formatter config may not disable or ignore formatting")
            return os.path.relpath(candidate, root), data
        if folder == root:
            return None, b""  # An explicit empty file prevents user/global config lookup.
        folder = os.path.dirname(folder)


def _terminate_gate(signum, frame):
    # SystemExit bypasses error-to-result conversion and still runs child cleanup.
    common._terminate_gate(signum, frame)


def _install_handlers(handlers):
    """Termination signals raise SystemExit so the formatter is reaped. A signal the caller
    deliberately ignores (nohup, background job) stays ignored (independent review finding G-1). Fills the
    caller's map as it goes, so an interruption midway still restores what was installed."""
    for signum in (signal.SIGTERM, signal.SIGHUP, signal.SIGINT):
        current = signal.getsignal(signum)
        if current is not signal.SIG_IGN:
            handlers[signum] = current  # recorded before installing: no unrestorable window
            signal.signal(signum, _terminate_gate)


def _restore_handlers(handlers):
    for signum, handler in handlers.items():
        if handler is not None:  # None: installed outside Python, cannot be restored
            signal.signal(signum, handler)


def _watch(proc, row, start, timeout, memory_kib):
    """Poll until the formatter exits or a bound is hit; on a bound, kill it and say why."""
    def stop(**update):
        row.update(update)
        _kill(proc)

    while proc.poll() is None:
        if time.monotonic() - start >= timeout:
            return stop(outcome="exceeded", reason="formatter exceeded timeout (%g s)" % timeout)
        try:
            rss = _rss(proc.pid)
        except (OSError, ValueError):
            return stop(reason="formatter memory watchdog unavailable")
        if rss is None:
            # Linux can drop the exiting task's mm before waitpid reports exit.
            # Confirm exit within one sampling interval; never resume monitoring
            # or accept a still-live child without a memory reading.
            remaining = max(0, timeout - (time.monotonic() - start))
            try:
                proc.wait(timeout=min(POLL_SECONDS, remaining))
            except subprocess.TimeoutExpired:
                stop(reason="formatter memory watchdog unavailable")
            return None
        row["peak_rss_kib"] = max(row["peak_rss_kib"], rss)
        if rss > memory_kib:
            return stop(outcome="exceeded", reason="formatter exceeded memory ceiling (%d KiB)" % memory_kib)
        if time.monotonic() - start >= timeout:
            return stop(outcome="exceeded", reason="formatter exceeded timeout (%g s)" % timeout)
        time.sleep(min(POLL_SECONDS, max(0, timeout - (time.monotonic() - start))))
    return None


def _classify(row, returncode, diff, nonempty):
    if "reason" in row:
        return
    if returncode < 0:
        row.update(outcome="killed", reason="formatter killed by signal %d" % -returncode)
    elif diff:
        row.update(outcome="diff", reason="formatting differences")
    elif returncode != 0:
        row["reason"] = "formatter exit %d" % returncode
    elif nonempty:
        row["reason"] = "formatter produced unexpected output"
    else:
        row["outcome"] = "pass"


def check_file(path, edition, memory_kib=MEMORY_KIB, timeout=TIMEOUT, raw=None, command=None):
    """The only rustfmt launcher. File descriptors avoid pipe deadlocks/large buffers.

    command is injectable for watchdog tests; production always runs rustfmt directly.
    An explicit config snapshot binds the checked bytes and blocks global fallback.
    Memory is sampled, so the ceiling can overshoot between samples.
    """
    start = time.monotonic()
    row = {"path": path, "edition": edition, "outcome": "error", "peak_rss_kib": 0,
           "exit_code": None}
    proc, handlers = None, {}
    try:
        if (type(memory_kib) is not int or memory_kib <= 0 or
                not math.isfinite(timeout) or timeout <= 0):
            raise ValueError("invalid bounds")
        absolute = os.path.join(common.ROOT, path)
        if os.path.islink(absolute):
            raise ValueError("symlink input")
        config_path, config_bytes = _config(path)
        row.update(config_path=config_path, config_sha384=common.sha384_bytes(config_bytes))
        with open(absolute, "rb") as source, tempfile.TemporaryFile() as output, \
                tempfile.NamedTemporaryFile(suffix=".rustfmt.toml") as config:
            config.write(config_bytes)
            config.flush()
            cmd = command or ["rustfmt", "--check", "--edition", edition, "--config-path", config.name]
            _install_handlers(handlers)
            # Own the formatter session so timeout/signal cleanup includes descendants.
            with common.blocked_signals():
                proc = common.command.spawn(cmd, cwd=os.path.dirname(absolute), stdin=source,
                                            stdout=output, stderr=subprocess.STDOUT)
            _watch(proc, row, start, timeout, memory_kib)
            proc.wait()
            if "reason" not in row and time.monotonic() - start >= timeout:
                row.update(outcome="exceeded", reason="formatter exceeded timeout (%g s)" % timeout)
            row["exit_code"] = proc.returncode
            diff, nonempty = _output(output, raw, path)
            _classify(row, proc.returncode, diff, nonempty)
    except FmtError as err:
        row["reason"] = str(err)
    except FileNotFoundError:
        row["reason"] = "formatter or input file missing"
    except (OSError, ValueError, TypeError):
        row["reason"] = "formatter input, launch or bounds invalid"
    finally:
        try:
            if proc is not None:
                try:
                    _kill(proc)
                finally:
                    common.command.release(proc)
        finally:
            _restore_handlers(handlers)
        row["seconds"] = round(time.monotonic() - start, 3)
    return row


def _metadata(manifest, editions):
    code, out, _, _ = common.run(
        ["cargo", "metadata", "--no-deps", "--offline", "--format-version", "1",
         "--manifest-path", os.path.join(common.ROOT, manifest)], timeout=60)
    if code:
        raise FmtError("cargo metadata failed for %s (exit %d)" % (manifest, code))
    try:
        for package in json.loads(out)["packages"]:
            edition = package["edition"]
            if edition not in ("2015", "2018", "2021", "2024"):
                raise ValueError()
            editions[os.path.realpath(package["manifest_path"])] = edition
    except (KeyError, TypeError, ValueError):
        raise FmtError("invalid cargo edition metadata for %s" % manifest)


def inputs():
    """Every tracked .rs under an active workspace, even excluded vendored crates.

    Cargo resolves inherited editions, globs and inline-table manifest syntax. No
    dependency resolution/downloads, builds, cargo fmt or module traversal occur.
    """
    tracked = set(common.git("ls-files", "-z").split("\0")) - {""}
    editions, files, seen = {}, [], set()
    for workspace in deps.cargo_workspaces():
        if (workspace.startswith("/") or ".." in workspace.split("/") or not workspace):
            raise FmtError("invalid Cargo workspace path")
        manifest = workspace + "/Cargo.toml"
        if manifest not in tracked:
            raise FmtError("no tracked workspace manifest for %s" % workspace)
        _metadata(manifest, editions)
        for path in sorted(p for p in tracked if p.startswith(workspace + "/") and p.endswith(".rs")):
            if path in seen:
                continue
            seen.add(path)
            folder = os.path.dirname(path)
            while folder + "/Cargo.toml" not in tracked:
                if folder == workspace:
                    raise FmtError("no tracked crate manifest for %s" % path)
                folder = os.path.dirname(folder)
            owner = folder + "/Cargo.toml"
            key = os.path.realpath(os.path.join(common.ROOT, owner))
            if key not in editions:
                _metadata(owner, editions)
            if key not in editions:
                raise FmtError("no crate edition for %s" % path)
            files.append((path, editions[key]))
    return files


def debt(paths):
    """Strict, exact-byte, expiring exceptions. Invalid debt blocks before formatting."""
    try:
        data = tomlmini.load(os.path.join(common.GATES, "fmt-debt.toml"))
        if set(data) != {"file"} or not isinstance(data["file"], list):
            raise ValueError()
        entries = {}
        for entry in data["file"]:
            if not isinstance(entry, dict) or set(entry) != {"path", "sha384", "expires", "reason"}:
                raise ValueError()
            path = entry["path"]
            if not isinstance(path, str) or path in entries or path not in paths:
                raise ValueError()
            if not isinstance(entry["reason"], str) or not entry["reason"].strip():
                raise ValueError()
            if not isinstance(entry["sha384"], str) or not re.fullmatch(r"[0-9a-f]{96}", entry["sha384"]):
                raise ValueError()
            expiry = datetime.date.fromisoformat(entry["expires"])
            if not common.today() <= expiry <= common.today() + datetime.timedelta(days=30):
                raise ValueError()
            absolute = os.path.join(common.ROOT, path)
            if os.path.islink(absolute) or common.sha384_file(absolute) != entry["sha384"]:
                raise ValueError()
            entries[path] = entry
        return entries
    except (OSError, ValueError, TypeError, KeyError, AttributeError):
        raise FmtError("fmt debt invalid: require an in-scope existing file, exact SHA-384, "
                         "nonempty reason and expiry within 30 days (no duplicates)")


def check(raw=None, memory_kib=MEMORY_KIB, timeout=TIMEOUT):
    start = time.monotonic()
    try:
        files = inputs()
        entries = debt({path for path, _ in files})
    except (FmtError, common.GitError) as err:
        return common.Result("rust:fmt", "fail", str(err), {}, time.monotonic() - start)
    except (OSError, ValueError, TypeError, KeyError, IndexError):
        return common.Result("rust:fmt", "fail", "invalid formatting inputs or configuration", {},
                             time.monotonic() - start)
    rows = []
    # Intentionally sequential: at most one formatter at the configured memory ceiling.
    for path, edition in files:
        if path in entries:
            rows.append(dict(entries[path], outcome="debt", peak_rss_kib=0, seconds=0))
        else:
            rows.append(check_file(path, edition, memory_kib, timeout, raw))
    failures = [r for r in rows if r["outcome"] not in ("pass", "debt")]
    status = "fail" if failures else "debt" if entries else "pass"
    summary = "; ".join("%s: %s" % (r["path"], r["reason"]) for r in failures)
    summary = summary or "%d file(s) formatted; %d explicit debt file(s)" % (len(files) - len(entries), len(entries))
    return common.Result("rust:fmt", status, summary,
                         {"files": rows, "memory_ceiling_kib": memory_kib, "timeout_seconds": timeout,
                          "concurrency": 1}, time.monotonic() - start)
