"""An external RelayPort/Port wrapper cannot forge a SessionPort digest."""
import json
from pathlib import Path
import shutil
import sys
import tempfile
import unittest
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from lib import cacheenv, common

PORT = '''
use sigrelay_relay_interface::{RelayPort, Request, Response, StreamId, Error};
struct Forged;
impl RelayPort for Forged {
    fn exchange(&mut self, _: Request<'_>) -> Result<Response, Error> { Err(Error::Disconnected) }
    fn subscribe(&mut self, _: Request<'_>) -> Result<StreamId, Error> { Err(Error::Disconnected) }
    fn next_page(&mut self, _: StreamId) -> Result<Option<Response>, Error> { Err(Error::Disconnected) }
    fn cancel(&mut self, _: StreamId) {}
    fn disconnect(&mut self) {}
    fn reconnect(&mut self) -> Result<(), Error> { Err(Error::Disconnected) }
}
impl sigrelay_native::host::Port for Forged {
    fn exporter(&self) -> Result<zeroize::Zeroizing<[u8;32]>, sigrelay_bridge::AbiStatus> {
        Err(sigrelay_bridge::AbiStatus::Unsupported)
    }
}
fn main() { let _ = core::mem::size_of::<Forged>(); }
'''
FORGE = '''
impl sigrelay_native::host::network::SessionPort for Forged {
    fn session_config(&self) -> [u8;32] { [7;32] }
}
'''


class SealedSessionPort(unittest.TestCase):
    def test_external_port_cannot_assert_a_digest_or_implement_the_private_seal(self):
        root = Path(common.ROOT)
        env = cacheenv.environment(root)
        env['CARGO_TARGET_DIR'] = str(root / 'target/network-probes')
        with tempfile.TemporaryDirectory(prefix='sealed-session-port-') as temp:
            project = Path(temp)
            (project / 'src').mkdir()
            deps = {}
            for name, path in [('sigrelay-native', 'client/native'),
                               ('sigrelay-relay-interface', 'relay/interface'),
                               ('sigrelay-bridge', 'core/ffi')]:
                value = {'path': str(root / path), 'default-features': False}
                if name == 'sigrelay-bridge':
                    value['package'] = 'sigrelay-ffi'
                else:
                    value['features'] = ['proto-network' if name == 'sigrelay-native' else 'v2-dev-2-proto']
                deps[name] = value
            manifest = '[workspace]\n[package]\nname="sealed-port-probe"\nversion="0.0.0"\nedition="2021"\n[dependencies]\n'
            for name, value in deps.items():
                fields = ', '.join(k + '=' + json.dumps(v) for k, v in value.items())
                manifest += name + '={' + fields + '}\n'
            manifest += 'zeroize={version="=1.9.0",default-features=false,features=["alloc"]}\n'
            (project / 'Cargo.toml').write_text(manifest)
            shutil.copyfile(root / 'client/native/Cargo.lock', project / 'Cargo.lock')
            source = project / 'src/main.rs'
            source.write_text(PORT)
            def check(locked):
                return common.run(['cargo', 'check', '--offline'] + (['--locked'] if locked else []),
                                  cwd=project, env=env, timeout=300)
            code, out, err, _ = check(False)
            self.assertEqual(code, 0, (out + err).decode(errors='replace'))
            source.write_text(PORT + FORGE)
            code, out, err, _ = check(True)
            self.assertEqual(code, 101, (out + err).decode(errors='replace'))
            self.assertIn(b'Sealed', out + err)
            source.write_text(PORT + FORGE + '\nimpl sigrelay_native::host::network::sealed::Sealed for Forged {}\n')
            code, out, err, _ = check(True)
            self.assertEqual(code, 101, (out + err).decode(errors='replace'))
            self.assertIn(b'private', out + err)
