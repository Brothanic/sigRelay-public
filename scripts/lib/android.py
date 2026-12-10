"""Native Android freeze and single C ABI owner policy (no Android tools in Fast)."""

import re
from pathlib import Path

from . import common, tomlmini


def crate_types(root, manifest):
    text = (Path(root) / manifest).read_text()
    section = re.search(r'^\[lib\]\n(.*?)(?=^\[|\Z)', text, re.M | re.S)
    return tomlmini.loads(section[1]).get('crate-type') if section else None


def problems(root):
    root = Path(root)
    pin = tomlmini.load(str(root / 'gates/toolchains.toml'))['android']
    rust = tomlmini.load(str(root / 'rust-toolchain.toml'))['toolchain']['channel']
    config = tomlmini.load(str(root / '.cargo/config.toml'))
    failures = []
    if (pin['rust'] != rust or pin['target'] != 'aarch64-linux-android'
            or pin['ndk'] != '28.2.13676358' or pin['api'] != 28
            or pin['linker'] != 'aarch64-linux-android28-clang' or pin['ar'] != 'llvm-ar'
            or pin['profiles'] != ['v2-dev-2', 'v2-dev-2-proto']):
        failures.append('Android freeze differs from reviewed native build policy')
    if (config['target'][pin['target']]['linker'] != pin['linker']
            or config['env']['CC_aarch64_linux_android'] != pin['linker']
            or config['env']['AR_aarch64_linux_android'] != pin['ar']):
        failures.append('Cargo target config differs from Android freeze')
    if (pin['abi_owner'] != 'client/native' or pin['ffi_crate_type'] != ['rlib']
            or crate_types(root, 'core/ffi/Cargo.toml') != ['rlib']
            or set(crate_types(root, 'client/native/Cargo.toml') or []) != {'rlib', 'cdylib'}):
        failures.append('C ABI must have only the native composition root as cdylib owner')
    return failures


def check():
    # The gate machinery also runs in repositories with no Rust/native project.
    root = Path(common.ROOT)
    scoped = ('core/Cargo.toml', 'core/ffi/Cargo.toml', 'client/native/Cargo.toml')
    if not any((root / name).exists() for name in scoped):
        return common.Result('android:abi-owner', 'pass', 'no native/core project in scope')
    try:
        failures = problems(common.ROOT)
    except (OSError, ValueError, KeyError, TypeError):
        failures = ['Android freeze or ABI owner manifests missing/invalid']
    return common.Result('android:abi-owner', 'fail' if failures else 'pass',
                         '; '.join(failures) if failures else 'native sole cdylib owner; Android config matches freeze',
                         {'problems': failures})


def expected_symbols(header):
    text = Path(header).read_text()
    operations = re.findall(r'^SR_OPERATION\((\w+)\);', text, re.M)
    explicit = re.findall(r'\b(sigrelay_v2dev_abi_v1_\w+)\s*\(', text)
    return sorted(set(['sigrelay_v2dev_abi_v1_' + op for op in operations] + explicit + re.findall(r'JNI_EXPORT: (\w+)', text)))


def verify_elf(path, bin_dir, header):
    """Reject extra exports too: only the header's ABI may escape this DSO."""
    code, out, _, _ = common.run([str(Path(bin_dir) / 'llvm-readelf'), '-h', str(path)])
    if code or not all(x in out for x in (b'ELF64', b'AArch64', b'DYN (Shared object file)')):
        raise ValueError('not an AArch64 ELF64 shared object')
    code, symbols, _, _ = common.run([str(Path(bin_dir) / 'llvm-nm'), '-D', '--defined-only',
                                    '--extern-only', '--format=posix', str(path)])
    exported = sorted(line.split()[0] for line in symbols.decode().splitlines() if line.strip())
    if code or exported != expected_symbols(header):
        raise ValueError('dynamic exports differ from public C header')
    return {'elf_header': out.decode(), 'exports': exported, 'sha384': common.sha384_file(path)}


def verify_release_isolation(path):
    """Ordinary release has no app bootstrap or PROTO-only storage format."""
    data = Path(path).read_bytes()
    if any(token in data for token in (b'sigrelay-proto-v1', b'SRDEVKEY', b'SRNETKEY', b'u10-benchmark-v1', b'U10P\x02', b'U10R\x02', b'SRNETCFG', b'session-public.bin', b'sigrelay-proto-network-v1')):
        raise ValueError('PROTO-only storage code in ordinary release DSO')
    return {'proto_storage_absent': True}


def verify_lock_test(path, bin_dir):
    """Compile/link evidence only: Android smoke code must import actual flock."""
    code, out, _, _ = common.run([str(Path(bin_dir) / 'llvm-nm'), '-D', '--undefined-only',
                                 '--format=posix', str(path)])
    imports = {line.split()[0].split('@')[0] for line in out.decode().splitlines() if line.strip()}
    if code or 'flock' not in imports:
        raise ValueError('Android store smoke executable does not reference flock')
    if b'lock() not supported' in Path(path).read_bytes():
        raise ValueError('Android store smoke executable contains std unsupported lock fallback')
    return {'flock_import': True, 'std_unsupported_lock_fallback': False,
            'sha384': common.sha384_file(path),
            'execution': "pending (U10, owner's S23)"}


def build_proto_app(output, pin, bins, env, network=False):
    """Separate optimized fixture binary; never weaken the release guard."""
    feature = 'proto-network-app' if network else 'proto-app'
    target = output / ('android-' + feature)
    cmd = ['cargo', 'build', '--locked', '--profile', 'proto-app', '--lib',
           '--manifest-path', 'client/native/Cargo.toml', '--target', pin['target'],
           '--target-dir', str(target), '--no-default-features', '--features', feature]
    code, out, err, seconds = common.run(cmd, env=env, timeout=1200)
    (output / 'build-proto-app.log').write_bytes(out + err)
    if code:
        raise ValueError('PROTO app build failed; see build-proto-app.log')
    library = target / pin['target'] / 'proto-app/libsigrelay_native.so'
    result = {'command': cmd, 'seconds': seconds}
    result.update(verify_elf(library, bins, Path(common.ROOT) / 'core/ffi/include/sigrelay.h'))
    result.update(verify_lock_test(library, bins))
    if network:
        data = Path(env['SIGRELAY_NETWORK_CONFIG']).read_bytes()
        artifact = library.read_bytes()
        if any(token in artifact for token in (b'ca-key.pem', b'leaf-key.der', b'SIGRELAY_TEST_TLS')):
            raise ValueError('test/private TLS input names present in network DSO')
        if data not in artifact:
            raise ValueError('network DSO does not contain exact compiled public config')
        result['compiled_config_sha384'] = common.sha384_bytes(data)
    # Exercise the existing compile-time fixture release rejection on same graph.
    # Preserve the selected feature graph; only the profile argument changes.
    reject = list(cmd)
    reject[reject.index('--profile') + 1] = 'release'
    code, out, err, _ = common.run(reject, env=env, timeout=1200)
    (output / 'release-fixture-rejection.log').write_bytes(out + err)
    if not code or b'fixtures are release-excluded' not in out + err:
        raise ValueError('release fixture guard did not reject PROTO app')
    result['release_fixture_rejection'] = True
    return result
