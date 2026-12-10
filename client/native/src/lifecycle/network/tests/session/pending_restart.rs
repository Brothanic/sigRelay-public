use super::*;
use sigrelay_bridge::bootstrap::Factory;
use std::net::{Ipv4Addr, SocketAddr};

const CHILD_ROOT: &str = "SIGRELAY_TEST_PENDING_ROOT";
const CHILD_TEST: &str =
    "lifecycle::network::tests::session::pending_restart::sender_exit_then_reopen_on_an_independent_pair";
const MESSAGE: &str = "synthetic pending message";

struct Reopen {
    root: PathBuf,
    keys: Keys,
    address: SocketAddr,
    ca: Vec<u8>,
    emitted: Arc<Mutex<Vec<Vec<u8>>>>,
    mode: SubmitFixture,
}
impl Factory for Reopen {
    fn provision(&mut self, create: bool) -> Result<Box<dyn Host>, E> {
        assert!(!create);
        let mut association = setup().association;
        association.config = network::config_digest(self.address, &self.ca)?;
        let account = NetworkAccount::open(&self.root, self.keys.clone(), association)?;
        let (sender, receiver) = account.views();
        Ok(Box::new(network::open(
            &account.load_bundle()?.authority,
            sender,
            receiver,
            RecordedSubmit {
                port: Deferred::new(self.address, self.ca.clone().into())?,
                mode: self.mode,
                emitted: self.emitted.clone(),
            },
        )?))
    }

    fn reset(&mut self) -> Result<(), E> {
        Err(E::Unsupported)
    }
}

fn send_then_exit(root: PathBuf) {
    let mut input = std::io::stdin().lock();
    let mut mode = [0; 1];
    let mut port = [0; 2];
    let mut length = [0; 4];
    input.read_exact(&mut mode).unwrap();
    input.read_exact(&mut port).unwrap();
    input.read_exact(&mut length).unwrap();
    let mut context = vec![0; u32::from_be_bytes(length) as usize];
    let mut fixture_root = Zeroizing::new(vec![0; 32]);
    input.read_exact(&mut context).unwrap();
    input.read_exact(&mut fixture_root).unwrap();
    let keys = Keys::default();
    keys.0
        .lock()
        .unwrap()
        .insert(NETWORK_NAMESPACE, (context, fixture_root));
    let ca = fs::read(PathBuf::from(std::env::var_os("SR_SESSION_TLS").unwrap()).join("ca.der"))
        .unwrap();
    let mut factory = Reopen {
        root: root.clone(),
        keys,
        address: (Ipv4Addr::LOCALHOST, u16::from_be_bytes(port)).into(),
        ca,
        emitted: Arc::new(Mutex::new(Vec::new())),
        mode: if mode == [1] {
            SubmitFixture::LoseReply
        } else {
            SubmitFixture::CaptureOnly
        },
    };
    let mut host = factory.provision(false).unwrap();
    host.execute(Command::Login).unwrap();
    let pending = host.execute(Command::Send(MESSAGE)).unwrap();
    assert!(pending[4] == 1);
    let frames = factory.emitted.lock().unwrap();
    assert!(frames.len() == 1);
    // Preserve only the encrypted envelope for exact-byte comparison by the parent.
    fs::write(root.join("pending-test-envelope"), &frames[0]).unwrap();
}

fn send_in_child(root: &Path, keys: &Keys, port: u16, forwarded: bool) {
    let mut child = ChildGuard(
        Process::new(std::env::current_exe().unwrap())
            .args(["--exact", CHILD_TEST, "--ignored"])
            .env(CHILD_ROOT, root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let mut input = child.0.stdin.take().unwrap();
    input.write_all(&[u8::from(forwarded)]).unwrap();
    input.write_all(&port.to_be_bytes()).unwrap();
    // This in-memory fixture stands in for the platform key service. Transfer its
    // synthetic wrapping state only over the private stdin pipe.
    {
        let keyring = keys.0.lock().unwrap();
        let (context, fixture_root) = keyring.get(&NETWORK_NAMESPACE).unwrap();
        assert!(fixture_root.len() == 32);
        blob(&mut input, context);
        input.write_all(fixture_root).unwrap();
    }
    drop(input);
    let mut output = String::new();
    child
        .0
        .stdout
        .take()
        .unwrap()
        .read_to_string(&mut output)
        .unwrap();
    assert!(
        child.0.wait().unwrap().success() && output.contains("1 passed"),
        "{output}"
    );
}

fn exercise(root: &Path, keys: &Keys, address: SocketAddr, ca: &[u8], peer: &mut ChildGuard) {
    for forwarded in [false, true] {
        send_in_child(root, keys, address.port(), forwarded);
        // The sending process has exited. Reopen the same protected files with a fresh host.
        let mut factory = Reopen {
            root: root.to_path_buf(),
            keys: keys.clone(),
            address,
            ca: ca.to_vec(),
            emitted: Arc::new(Mutex::new(Vec::new())),
            mode: SubmitFixture::Forward,
        };
        let mut host = factory.provision(false).unwrap();
        let row = host.execute(Command::Pending(0)).unwrap();
        assert!(row[2] == 2 && row[4] == 1 && row[40..48] == 1u64.to_le_bytes());
        assert!(row[48..56] == 1u64.to_le_bytes());
        assert!(sigrelay_crypto::messaging::payload_equal(
            &row[64..],
            MESSAGE.as_bytes()
        ));
        let id: [u8; 32] = row[8..40].try_into().unwrap();
        assert!(id != [0; 32]);
        let end = host.execute(Command::Pending(1)).unwrap();
        assert!(end[2] == 5 && end[60] & 64 != 0 && end[48..56] == 1u64.to_le_bytes());
        assert!(opcode(peer, 3)[1] == u8::from(forwarded));

        host.execute(Command::Login).unwrap();
        let retry = host.execute(Command::Retry(&id)).unwrap();
        assert!(retry[4] == 2 && retry[8..40] == id);
        let end = host.execute(Command::Pending(0)).unwrap();
        assert!(end[2] == 5 && end[60] & 64 != 0 && end[48..56] == 0u64.to_le_bytes());
        let path = root.join("pending-test-envelope");
        let exact = fs::read(&path).unwrap();
        fs::remove_file(path).unwrap();
        let frames = factory.emitted.lock().unwrap();
        assert!(frames.len() == 1 && frames[0] == exact);
        assert!(opcode(peer, 3)[1] == u8::from(!forwarded));
        assert!(opcode(peer, 3)[1] == 0, "cursor suppresses repeat delivery");
    }
}

/// Both rounds run on their own pair: a fresh edge namespace, phone DeviceRef and peer. Each round's child sender and
/// parent reopen use the same protected account, so this phone presents 4 login challenges and the peer 1; the main
/// session test's Logins never share this pair's 60 s login window (V2-META-012).
#[test]
#[ignore = "requires fresh owned PostgreSQL namespace and separate built edge/peer; session integration gate"]
fn sender_exit_then_reopen_on_an_independent_pair() {
    if let Some(root) = std::env::var_os(CHILD_ROOT) {
        send_then_exit(PathBuf::from(root));
        return;
    }
    let root = Directory::new();
    let keys = Keys::default();
    let (mut f, account) = launch(&root.0, &keys);
    // The child sender and the parent reopen open these protected files themselves.
    drop(account);
    f.serve();
    opcode(&mut f.peer, 1);
    exercise(&root.0, &keys, f.address, &f.ca, &mut f.peer);
    f.stop();
}
