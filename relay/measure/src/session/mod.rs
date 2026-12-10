//! Public-only edge process. This target's feature graph excludes the native client.
use sigrelay_relay_edge::{
    clock::{LoginDeadline, LoginStart},
    Connection, DeviceKeys, Devices,
};
use sigrelay_relay_interface::{storage::Principal, Error};
use sigrelay_relay_postgres::{maintenance::Maintenance, Store};
use sigrelay_session_public::{Pair, Record};
use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    path::Path,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::{Duration, SystemTime, UNIX_EPOCH},
};
mod server;
struct Public(Pair, [Principal; 2]);
impl Devices for Public {
    fn current(&self, d: [u8; 32]) -> Result<DeviceKeys, Error> {
        let (p, share, auth) = self.0.current(d)?;
        let principal = self
            .1
            .iter()
            .find(|pinned| pinned.device == p.device)
            .ok_or(Error::Rejected)?;
        Ok((*principal, share, auth))
    }
    fn login_current(&self, d: [u8; 32], deadline: LoginDeadline) -> Result<DeviceKeys, Error> {
        deadline.check()?;
        // Use the same installed enrollment for Login and established requests.
        self.current(d)
    }
    fn admit(&self, _: Principal, _: [u8; 32]) -> Result<(), Error> {
        // Store checks the exact sender grant after acquiring its serving permit.
        Ok(())
    }
}
/// Epoch sample for connection-local Login time. The adapter owns storage time (META042 CLOCK).
fn clock() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|t| u64::try_from(t.as_millis()).ok())
        .unwrap_or(u64::MAX)
}
#[derive(Clone)]
struct Database {
    socket: std::path::PathBuf,
    port: u16,
}
impl Database {
    /// Relay time is maintenance's durable high-water clock over the host clocks (META042 CLOCK).
    fn connect(&self, role: &str) -> Result<Store, Error> {
        Store::connect(&self.socket, self.port, "postgres", role)
    }
    /// Serving sessions connect under the maintenance gate (META042 C3).
    fn gated(&self, maintenance: &Maintenance, role: &str) -> Result<Store, Error> {
        maintenance.connect(&self.socket, self.port, "postgres", role)
    }
}
fn provision(store: &mut Store, pair: &Pair) -> Result<(), Error> {
    let mut entries = Vec::new();
    for (i, recipient) in pair.records().iter().enumerate() {
        let sender = pair.records().get(i ^ 1).ok_or(Error::Rejected)?;
        let d = &recipient.incoming;
        entries.push((
            sigrelay_relay_postgres::Direction {
                route: sender.route,
                queue: recipient.queue,
                sender: sender.account,
                recipient: recipient.account,
                retention_ms: 86_400_000,
                context: d.context,
                item: d.item,
                key_id: d.key_id,
                indices: [0, 0],
                direction: d.direction,
            },
            sigrelay_relay_postgres::Device {
                device: recipient.device,
                account: recipient.account,
                generation: recipient.generation,
                enrolled_after: 0,
            },
        ));
    }
    let [(reverse, p0), (forward, p1)] = entries.as_slice() else {
        return Err(Error::Rejected);
    };
    store.provision_pair((forward, p1), (reverse, p0))
}
fn blob(r: &mut impl Read, max: usize) -> Result<zeroize::Zeroizing<Vec<u8>>, Error> {
    let mut n = [0; 4];
    r.read_exact(&mut n).map_err(|_| Error::Rejected)?;
    let n = usize::try_from(u32::from_be_bytes(n)).map_err(|_| Error::Rejected)?;
    if n == 0 || n > max {
        return Err(Error::Rejected);
    }
    let mut b = zeroize::Zeroizing::new(vec![0; n]);
    r.read_exact(&mut b[..]).map_err(|_| Error::Rejected)?;
    Ok(b)
}
/// stdin framing: TLS chain leaf DER, PKCS8 key DER, exactly two public records,
/// literal SERVE newline, then STOP newline/EOF. No arbitrary commands or SQL.
/// TLS setup credentials belong to the edge; client authority is unrepresentable.
pub fn run() -> Result<(), Error> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() != 2 {
        return Err(Error::Rejected);
    }
    let database = Database {
        socket: Path::new(args.first().ok_or(Error::Rejected)?).to_path_buf(),
        port: args
            .get(1)
            .and_then(|s| s.to_str())
            .and_then(|s| s.parse().ok())
            .ok_or(Error::Rejected)?,
    };
    // Retain the actual reserved socket throughout setup; no probe/rebind race.
    let listener =
        TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).map_err(|_| Error::Disconnected)?;
    writeln!(
        std::io::stdout(),
        "BOUND_READY {}",
        listener
            .local_addr()
            .map_err(|_| Error::Disconnected)?
            .port()
    )
    .map_err(|_| Error::Disconnected)?;
    std::io::stdout().flush().map_err(|_| Error::Disconnected)?;
    let mut input =
        sigrelay_session_public::TimedInput::stdin(sigrelay_session_public::SETUP_WINDOW)?;
    let certificate = rustls::pki_types::CertificateDer::from(blob(&mut input, 16384)?.to_vec());
    let key_bytes = blob(&mut input, 16384)?;
    let key = rustls::pki_types::PrivatePkcs8KeyDer::from(key_bytes.as_slice());
    let tls = sigrelay_relay_edge::tls::server(vec![certificate], key.into())
        .map_err(|_| Error::Rejected)?;
    drop(key_bytes);
    let pair = Pair::new(Record::read(&mut input)?, Record::read(&mut input)?)?;
    let mut marker = [0; 6];
    input.read_exact(&mut marker).map_err(|_| Error::Rejected)?;
    if marker != *b"SERVE\n" {
        return Err(Error::Rejected);
    }
    let mut store = database.connect("relay_maintenance")?;
    store.initialize()?;
    provision(&mut store, &pair)?;
    let [first, second] = pair.records();
    let bindings = [
        store.bind_enrollment(first.principal())?,
        store.bind_enrollment(second.principal())?,
    ];
    let mut maintenance = Maintenance::default();
    maintenance.startup(&mut store)?;
    let mut server = server::Server::start(
        listener,
        tls,
        Arc::new(Public(pair, bindings)),
        database,
        store,
        maintenance,
    )?;
    input.session()?;
    input.interrupt_when(server.finished());
    println!("SERVING_READY");
    std::io::stdout().flush().map_err(|_| Error::Disconnected)?;
    let mut command = Vec::new();
    let result = input
        .by_ref()
        .take(5)
        .read_to_end(&mut command)
        .map_err(|_| Error::Disconnected);
    let stopped = server.stop();
    result?;
    stopped?;
    if command.is_empty() || command == b"STOP\n" {
        println!("STOPPED");
        Ok(())
    } else {
        Err(Error::Rejected)
    }
}
