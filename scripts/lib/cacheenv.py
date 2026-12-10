"""Gate-owned caches; explicit frozen-resolution environments may replace these."""
import os
import tempfile


def cache_root(root):
    return os.path.abspath(os.environ.get("SIGRELAY_GATE_CACHE") or
                           os.path.join(root, "target", "gates", "cache"))


def environment(root):
    cache = cache_root(root)
    return {"CARGO_HOME": os.path.join(cache, "cargo"),
            "GOMODCACHE": os.path.join(cache, "gomod"), "GOCACHE": os.path.join(cache, "gobuild"),
            "GOPATH": os.path.join(cache, "gopath")}


def writable(env, names):
    """Return fixed diagnostics, never the OS exception (which may contain secrets)."""
    for name in names:
        try:
            os.makedirs(env[name], exist_ok=True)
            with tempfile.TemporaryFile(dir=env[name]):
                pass
        except OSError:
            return "%s is not writable: %s; make this gate-owned cache writable before retrying" % (name, env[name])
    return None


def offline_miss(output):
    return any(marker in output.lower() for marker in (
        b"module lookup disabled", b"goproxy=off", b"no matching package named",
        b"attempting to make an http request", b"failed to download"))


def owned_build_caches(root, output):
    """Require explicit caches beneath this lane's Git ceiling; never host defaults."""
    from pathlib import Path
    ceiling = os.environ.get('GIT_CEILING_DIRECTORIES', '')
    owner = Path(ceiling).resolve() if ceiling and os.pathsep not in ceiling else None
    root, output = Path(root).resolve(), Path(output).resolve()
    if owner is None or root.parent != owner or owner not in output.parents:
        raise ValueError('build requires a lane-owned output and Git ceiling')
    result = {}
    for key in ('SIGRELAY_GATE_CACHE', 'PUB_CACHE'):
        value = os.environ.get(key)
        if not value or owner not in Path(value).resolve().parents:
            raise ValueError('build requires explicit lane-owned caches')
        result[key] = str(Path(value).resolve())
    return result
