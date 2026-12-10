"""U6 build identity and client logging regression guards."""
import fcntl
import importlib.util
import json
import hashlib
import io
import tarfile
import os
from pathlib import Path
import shlex
import sys
import tempfile
import unittest
from unittest.mock import patch
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from lib import cacheenv, common

ROOT = Path(__file__).resolve().parents[2]

def response(data, length=None):
    value = io.BytesIO(data)
    value.headers = {'Content-Length': str(len(data) if length is None else length)}
    return value

class PostgresGuards(unittest.TestCase):
    def test_download_retries_truncation_and_never_publishes_partial(self):
        with tempfile.TemporaryDirectory() as tmp, patch.dict(os.environ, {'SIGRELAY_GATE_CACHE': tmp}):
            spec = importlib.util.spec_from_file_location('pgbuild', ROOT / 'relay/postgres/build.py')
            module = importlib.util.module_from_spec(spec)
            spec.loader.exec_module(module)
            dest = Path(tmp) / 'source.tar'
            with patch.object(module.urllib.request, 'urlopen', side_effect=[response(b'x', 2), response(b'ok')]) as opened:
                module.download('https://example.invalid/source', dest)
            self.assertEqual(opened.call_count, 2)
            self.assertEqual(dest.read_bytes(), b'ok')
            dest.unlink()
            with patch.object(module.urllib.request, 'urlopen', side_effect=lambda *a, **k: response(b'x', 2)) as opened:
                with self.assertRaises(ValueError):
                    module.download('https://example.invalid/source', dest)
            self.assertEqual(opened.call_count, 3)
            self.assertFalse(dest.exists())
            self.assertFalse(dest.with_suffix('.tar.partial').exists())

    def test_download_missing_length_retries_and_cleans_partial(self):
        with tempfile.TemporaryDirectory() as tmp, patch.dict(os.environ, {'SIGRELAY_GATE_CACHE': tmp}):
            spec = importlib.util.spec_from_file_location('pgbuild', ROOT / 'relay/postgres/build.py')
            module = importlib.util.module_from_spec(spec)
            spec.loader.exec_module(module)
            dest = Path(tmp) / 'source.tar'
            def missing(*args, **kwargs):
                value = response(b'bad')
                value.headers = {}
                return value
            with patch.object(module.urllib.request, 'urlopen', side_effect=missing) as opened:
                with self.assertRaises(ValueError):
                    module.download('https://example.invalid/source', dest)
            self.assertEqual(opened.call_count, 3)
            self.assertFalse(dest.exists())
            self.assertFalse(dest.with_suffix('.tar.partial').exists())
            with patch.object(module.urllib.request, 'urlopen', side_effect=[missing(), response(b'ok')]) as opened:
                module.download('https://example.invalid/source', dest)
            self.assertEqual(opened.call_count, 2)
            self.assertEqual(dest.read_bytes(), b'ok')

    def load_build(self, cache, engine=''):
        with patch.dict(os.environ, SIGRELAY_GATE_CACHE=str(cache), SIGRELAY_PG_ENGINE=str(engine)):
            spec = importlib.util.spec_from_file_location('pgbuild', ROOT / 'relay/postgres/build.py')
            module = importlib.util.module_from_spec(spec)
            spec.loader.exec_module(module)
        return module

    def test_identity_uses_flags_pin_and_toolchain_not_lane_paths(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            a = self.load_build(root / 'lane-a', root / 'engine')
            b = self.load_build(root / 'lane-b', root / 'engine')
            local = self.load_build(root / 'lane-b')
            with patch.object(a, 'toolchain', return_value={'cc': 'compiler'}), \
                    patch.object(b, 'toolchain', return_value={'cc': 'compiler'}), \
                    patch.object(local, 'toolchain', return_value={'cc': 'compiler'}):
                self.assertEqual(a.identity_key(), b.identity_key())
                self.assertEqual(a.prefix(), b.prefix())
                self.assertNotEqual(a.STATE, b.STATE)
                self.assertEqual(a.identity_key(), local.identity_key())
                self.assertNotEqual(a.prefix(), local.prefix())
                for attr, changed in [('PIN', {}), ('FLAGS', ()), ('toolchain', lambda: {'cc': 'new compiler'})]:
                    with patch.object(b, attr, changed):
                        self.assertNotEqual(a.identity_key(), b.identity_key())

    def test_darwin_toolchain_ignores_kernel_point_updates(self):
        with tempfile.TemporaryDirectory() as tmp:
            module = self.load_build(tmp)

            def identify(platform_release, sdk):
                module.toolchain.cache_clear()
                with patch.object(module.sys, 'platform', 'darwin'), \
                        patch.object(module.platform, 'system', return_value='Darwin'), \
                        patch.object(module.platform, 'release', return_value=platform_release), \
                        patch.object(module.platform, 'machine', return_value='arm64'), \
                        patch.object(module.subprocess, 'check_output', side_effect=[
                            ('Apple clang\nTarget: arm64-apple-darwin' + platform_release + '\n').encode(),
                            b'make', b'/tools', b'26', sdk]):
                    return module.identity_key()

            original = identify('25.4.0', b'A')
            self.assertEqual(original, identify('25.5.1', b'A'))
            self.assertNotEqual(original, identify('26.0.0', b'A'))
            self.assertNotEqual(original, identify('25.4.0', b'B'))

    def test_build_identity_fails_closed(self):
        with tempfile.TemporaryDirectory() as tmp:
            module = self.load_build(tmp)
            with patch.object(module, 'toolchain', return_value={'cc': 'compiler'}):
                engine = module.engine_dir()
                engine.mkdir(parents=True)
                (engine / 'xlogreader.c').touch()
                (engine / 'provenance.json').write_text('{}')
                configured = shlex.join(['--prefix=' + str(module.prefix()), *module.FLAGS])
                record = {'identity': module.build_identity(), 'pg_config_configure': configured, 'success': True}
                marker = engine / 'build-complete.json'
                with patch.object(module, 'pg_config', return_value=configured):
                    marker.write_text(json.dumps(record))
                    self.assertTrue(module.cached_build_valid())
                    for key in ['build_sha256', 'configure_flags', 'source', 'toolchain']:
                        changed = dict(record, identity=dict(record['identity'], **{key: 'wrong'}))
                        marker.write_text(json.dumps(changed))
                        self.assertFalse(module.cached_build_valid())
                    marker.write_text(json.dumps(record))
                    with patch.object(module, 'pg_config', return_value='--wrong-route'):
                        self.assertFalse(module.cached_build_valid())

    def test_install_stages_clean_source_then_shared_lanes_reuse_readonly_engine(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            module = self.load_build(root / 'lane-a', root / 'shared')
            other = self.load_build(root / 'lane-b', root / 'shared')
            archive = io.BytesIO()
            with tarfile.open(fileobj=archive, mode='w:bz2') as tar:
                for name in ('Makefile', 'src/backend/access/transam/xlogreader.c'):
                    info = tarfile.TarInfo('postgresql-18.6/' + name)
                    data = b'fixture\n'
                    info.size = len(data)
                    tar.addfile(info, io.BytesIO(data))
            data = archive.getvalue()
            pin = dict(module.PIN, sha256=hashlib.sha256(data).hexdigest())

            with patch.object(module, 'PIN', pin), patch.object(other, 'PIN', pin), \
                    patch.object(module, 'toolchain', return_value={'cc': 'compiler'}), \
                    patch.object(other, 'toolchain', return_value={'cc': 'compiler'}):
                engine = module.engine_dir()
                flags = ['--prefix=' + str(module.prefix()), *module.FLAGS]
                configured = shlex.join(flags)

                def run(args, cwd=None, *, lock_fd):
                    if args[0] == './configure':
                        self.assertEqual(args[1:], flags)
                        self.assertTrue((cwd / 'Makefile').is_file())
                    if args[:2] == ['make', 'install']:
                        self.assertFalse(engine.exists())
                        dest = Path(args[2].removeprefix('DESTDIR='))
                        (dest / module.prefix().relative_to(engine.anchor)).mkdir(parents=True, exist_ok=True)

                try:
                    with patch.object(module.urllib.request, 'urlopen', side_effect=[
                            response(data), io.BytesIO(pin['sha256'].encode())]), \
                            patch.object(module, 'run', side_effect=run) as build_run, \
                            patch.object(module, 'pg_config', return_value=configured):
                        module.provision()
                    self.assertEqual(build_run.call_args_list[0].args[0], ['./configure', *flags])
                    self.assertTrue((engine / 'xlogreader.c').exists())
                    self.assertEqual(engine.stat().st_mode & 0o222, 0)
                    self.assertEqual((engine / 'xlogreader.c').stat().st_mode & 0o222, 0)
                    self.assertFalse(list(module.ENGINES.glob('.install-*')))
                    with patch.object(other, 'run'), patch.object(other, 'pg_config', return_value=configured), \
                            patch.object(other, 'install') as install:
                        other.provision()
                    install.assert_not_called()
                    self.assertEqual((module.STATE / 'build-complete.json').read_bytes(),
                                     (other.STATE / 'build-complete.json').read_bytes())
                finally:
                    if engine.exists():
                        for directory in (engine, *engine.rglob('*')):
                            if directory.is_dir():
                                directory.chmod(0o700)

    def test_unsealed_shared_engine_is_rejected_by_readers_and_sealed_by_provision(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            module = self.load_build(root / 'lane', root / 'shared')
            with patch.object(module, 'toolchain', return_value={'cc': 'compiler'}):
                engine = module.engine_dir()
                engine.mkdir(parents=True)
                (engine / 'xlogreader.c').touch()
                (engine / 'provenance.json').write_text('{}')
                configured = shlex.join(['--prefix=' + str(module.prefix()), *module.FLAGS])
                (engine / 'build-complete.json').write_text(json.dumps(dict(
                    identity=module.build_identity(), pg_config_configure=configured, success=True)))
                try:
                    with patch.object(module, 'pg_config', return_value=configured), \
                            patch.object(module, 'install') as install, patch.object(module, 'run'):
                        self.assertFalse(module.cached_build_valid())
                        module.provision()
                        self.assertTrue(module.cached_build_valid())
                        install.assert_not_called()
                finally:
                    engine.chmod(0o700)

    def test_invalid_shared_engine_refuses_while_reaping_only_its_stages(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            module = self.load_build(root / 'lane', root / 'shared')
            with patch.object(module, 'toolchain', return_value={'cc': 'compiler'}):
                engine = module.engine_dir()
                engine.mkdir(parents=True)
                staged = engine.with_name('.install-' + engine.name + '-00000000')
                work = module.STATE / 'tmp' / ('build-' + engine.name + '-00000000')
                other_key = engine.with_name('.install-' + '0' * 64 + '-00000000')
                alias = engine.with_name('.install-' + engine.name + '-00000001')
                locked_dir = staged / 'sealed'
                for path in (locked_dir, work, other_key):
                    path.mkdir(parents=True)
                    (path / 'data').touch()
                locked_dir.chmod(0o500)
                alias.symlink_to(other_key, target_is_directory=True)
                try:
                    with patch.object(module, 'install') as install:
                        with self.assertRaisesRegex(RuntimeError, 'invalid PostgreSQL engine'):
                            module.provision()
                    install.assert_not_called()
                    self.assertTrue(engine.is_dir() and other_key.is_dir() and alias.is_symlink())
                    self.assertFalse(staged.exists() or work.exists())
                finally:
                    if locked_dir.exists():
                        locked_dir.chmod(0o700)

    def test_build_command_inherits_the_key_lock(self):
        with tempfile.TemporaryDirectory() as tmp:
            module = self.load_build(tmp)
            module.STATE.mkdir()
            lock_path = module.STATE / 'key.lock'
            with lock_path.open('wb') as lock:
                fcntl.flock(lock, fcntl.LOCK_EX)
                # The child checks that the inherited descriptor belongs to
                # the lock file. No build tool runs in this test.
                code = ('import os, sys; '
                        'assert os.fstat(int(sys.argv[1])).st_ino == os.stat(sys.argv[2]).st_ino')
                module.run([sys.executable, '-B', '-c', code, str(lock.fileno()), str(lock_path)],
                           cwd=module.STATE, lock_fd=lock.fileno())

    def test_graph_resolution_mode_and_unreviewed_logger_rejection(self):
        graph = b'log v0.4.35\npostgres v0.19.12\ntokio-postgres v0.7.18\nsigrelay-relay-postgres v0.1.0\n'
        for online in ('0', '1'):
            with patch.dict(os.environ, {'SIGRELAY_CHECK_ONLINE': online}), \
                    patch.object(common, 'run', return_value=(0, graph, b'', 0)) as run:
                self.test_no_client_logging_backend_in_normal_graph()
                self.assertEqual('--offline' in run.call_args.args[0], online != '1')
            with patch.object(common, 'run', return_value=(0, graph + b'env_logger v0.1.0\n', b'', 0)):
                with self.assertRaises(AssertionError):
                    self.test_no_client_logging_backend_in_normal_graph()
        with patch.object(common, 'run', return_value=(101, b'', b'', 0)):
            with self.assertRaises(AssertionError):
                self.test_no_client_logging_backend_in_normal_graph()

    def test_no_client_logging_backend_in_normal_graph(self):
        # Every normal reverse dependency on log is reviewed here. A logger
        # (direct or transitive) adds a new parent and blocks the gate.
        code, out, _, _ = common.run(
            ['cargo', 'tree', '--locked'] +
            ([] if os.environ.get('SIGRELAY_CHECK_ONLINE') == '1' else ['--offline']) +
            ['--manifest-path', 'relay/Cargo.toml',
             '-p', 'sigrelay-relay-postgres', '-i', 'log', '--edges', 'normal', '--prefix', 'none'],
            cwd=ROOT, env=cacheenv.environment(ROOT), timeout=60)
        self.assertEqual(code, 0, 'client logging graph check failed')
        parents = {line.split()[0] for line in out.decode().splitlines() if line.strip()}
        self.assertEqual(parents, {'log', 'postgres', 'tokio-postgres', 'sigrelay-relay-postgres'})
