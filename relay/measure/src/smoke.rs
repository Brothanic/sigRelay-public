//! Development-only hardened PostgreSQL smoke. Never measurement evidence.
use sigrelay_bridge::host::{Command, Host};
use sigrelay_crypto::{login::AuthPin, messaging::DirectionSecret, XWingSecret};
use sigrelay_native::{
    fixtures,
    host::{Config, Direction, Identity, Incoming, NativeHost},
    transport::Transport,
};
use sigrelay_protocol::messaging::{Admission, Position};
use sigrelay_relay_edge::{
    clock::{LoginDeadline, LoginStart},
    Connection, DeviceKeys, Devices,
};
use sigrelay_relay_interface::{storage::Principal, Error};
use sigrelay_relay_postgres::{maintenance::Maintenance, Store};
use sigrelay_store::{development::DevelopmentAuthority, InMemory, Snapshot};
use std::{
    io::{BufRead, Write},
    net::{TcpListener, TcpStream},
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use zeroize::Zeroizing;
mod backend;
mod clients;
mod reference;
mod remote;
mod server;
mod telemetry;
use clients::*;
use remote::Server;
use telemetry::*;
fn monotonic_us() -> u128 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START
        .get_or_init(std::time::Instant::now)
        .elapsed()
        .as_micros()
}
fn startup_step(step: usize) -> Result<(), Error> {
    println!("{{\"startup_step\":{step}}}");
    std::io::stdout().flush().map_err(|_| Error::Disconnected)
}
fn clock() -> u64 {
    match SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|d| u64::try_from(d.as_millis()).ok())
    {
        Some(now) => now,
        None => {
            metrics_lock().failed = true;
            u64::MAX
        }
    }
}
/// One process-local high water for edge, storage and maintenance reads.
#[derive(Default)]
struct FixtureClock {
    offset: std::sync::atomic::AtomicU64,
    high_water: std::sync::atomic::AtomicU64,
}

impl FixtureClock {
    fn now(&self) -> u64 {
        let sample = clock()
            .checked_add(self.offset.load(Ordering::SeqCst))
            .unwrap_or_else(|| {
                metrics_lock().failed = true;
                u64::MAX
            });
        self.high_water
            .fetch_max(sample, Ordering::SeqCst)
            .max(sample)
    }
}
#[derive(Clone)]
struct Public {
    records: Arc<Vec<(Principal, fixtures::PublicDeviceFixture)>>,
}
impl Devices for Public {
    fn current(&self, device: [u8; 32]) -> Result<DeviceKeys, Error> {
        let (p, f) = self
            .records
            .iter()
            .find(|r| r.0.device == device)
            .ok_or(Error::Rejected)?;
        // Both fixture constructors already verify the certificate and keep its pins.
        Ok((*p, f.share.clone(), f.auth.clone()))
    }
    fn login_current(
        &self,
        device: [u8; 32],
        deadline: LoginDeadline,
    ) -> Result<DeviceKeys, Error> {
        deadline.check()?;
        self.current(device)
    }
    fn admit(&self, _: Principal, _: [u8; 32]) -> Result<(), Error> {
        Ok(())
    }
}
// Fixed hardened identities: callers cannot select the bootstrap operator.
#[derive(Clone)]
struct HostConfig {
    socket: PathBuf,
    port: u16,
    role: String,
    time: Arc<FixtureClock>,
}
impl HostConfig {
    fn maintenance_store(&self) -> Result<Store, Error> {
        if self.role != "relay_maintenance" {
            return Err(Error::Rejected);
        }
        self.store("relay_maintenance")
    }
    /// META042 CLOCK (decision CLOCK-D3 T2(a)): this fixture host keeps its offset clock as the labelled test relay
    /// clock (`test-hooks`, enabled only by this crate's `v2-dev-2-proto` fixture feature), so `expire` can move
    /// relay time a day forward.
    fn store(&self, role: &str) -> Result<Store, Error> {
        let mut s = Store::connect(&self.socket, self.port, "postgres", role)?;
        s.set_test_clock(self.clock());
        Ok(s)
    }
    /// Serving and control sessions connect under the maintenance gate (META042 C3).
    fn gated(&self, maintenance: &Maintenance, role: &str) -> Result<Store, Error> {
        if role == "relay_maintenance" && self.role != role {
            return Err(Error::Rejected);
        }
        let mut s = maintenance.connect(&self.socket, self.port, "postgres", role)?;
        s.set_test_clock(self.clock());
        Ok(s)
    }
    fn clock(&self) -> sigrelay_relay_postgres::Clock {
        let time = self.time.clone();
        Arc::new(move || time.now())
    }
}
pub fn run() -> Result<(), Error> {
    let args: Vec<_> = std::env::args().collect();
    if args.get(1).is_some_and(|s| s == "--edge") {
        return remote::serve(args.get(2..).ok_or(Error::Rejected)?);
    }
    if args.len() != 5 {
        return Err(Error::Rejected);
    }
    let config = HostConfig {
        socket: args.get(1).ok_or(Error::Rejected)?.clone().into(),
        port: args
            .get(2)
            .ok_or(Error::Rejected)?
            .parse()
            .map_err(|_| Error::Rejected)?,
        role: args.get(3).ok_or(Error::Rejected)?.clone(),
        time: Arc::default(),
    };
    let (material, public) = provision(None)?;
    let public = Public {
        records: Arc::new(public),
    };
    startup_step(1)?;
    let mut server = Server::start(config, public, args.get(4).ok_or(Error::Rejected)?)?;
    println!("{{\"startup_step\":2,\"edge_pid\":{}}}", server.pid()?);
    std::io::stdout().flush().map_err(|_| Error::Disconnected)?;
    let mut step = 2usize;
    let mut senders = Vec::new();
    let mut receivers = Vec::new();
    for route in 1..=4u8 {
        let base = usize::from(route)
            .checked_sub(1)
            .and_then(|n| n.checked_mul(4))
            .ok_or(Error::Rejected)?;
        senders.push(
            Factory::new(&server, material.get(base).ok_or(Error::Rejected)?, route)?.open()?,
        );
        step = step.checked_add(1).ok_or(Error::Rejected)?;
        startup_step(step)?;
        for slot in 1..=match route {
            1 => 2,
            2 => 1,
            3 => 3,
            _ => 2,
        } {
            receivers.push((
                usize::from(route)
                    .checked_sub(1)
                    .and_then(|n| n.checked_mul(3))
                    .and_then(|n| n.checked_add(slot))
                    .and_then(|n| n.checked_sub(1))
                    .ok_or(Error::Rejected)?,
                Receiver::start(Factory::new(
                    &server,
                    material
                        .get(base.checked_add(slot).ok_or(Error::Rejected)?)
                        .ok_or(Error::Rejected)?,
                    route,
                )?)?,
            ));
            step = step.checked_add(1).ok_or(Error::Rejected)?;
            startup_step(step)?;
        }
    }
    println!("{{\"ready\":true,\"edge_pid\":{}}}", server.pid()?);
    std::io::stdout().flush().map_err(|_| Error::Disconnected)?;
    let mut outcome = control(&server, &mut senders, &receivers);
    for sender in &mut senders {
        sender.close();
    }
    for (_, receiver) in &receivers {
        receiver.request_stop();
    }
    for (_, receiver) in receivers {
        let joined = receiver.join();
        if outcome.is_ok() {
            outcome = joined;
        }
    }
    drop(senders);
    let closed = server.shutdown();
    if outcome.is_ok() {
        outcome = closed;
    }
    outcome?;
    println!("{{\"listener_closed\":true}}");
    Ok(())
}
use std::io::Read;
fn device(p: Principal) -> sigrelay_relay_postgres::Device {
    sigrelay_relay_postgres::Device {
        device: p.device,
        account: p.account,
        generation: 2,
        enrolled_after: 0,
    }
}

fn recipient(route: u8) -> u8 {
    match route {
        1 => 2,
        2 => 1,
        3 => 4,
        _ => 5,
    }
}

fn provision(
    setup: Option<&mut Store>,
) -> Result<
    (
        Vec<DevelopmentAuthority>,
        Vec<(Principal, fixtures::PublicDeviceFixture)>,
    ),
    Error,
> {
    let mut material = Vec::new();
    let mut public = Vec::new();
    // Three distinct directions, each with one sender and three receiving roles.
    for route in 1..=4u8 {
        for slot in 0..4u8 {
            let mut bytes = Zeroizing::new([0; 384]);
            std::fs::File::open("/dev/urandom")
                .map_err(|_| Error::Rejected)?
                .read_exact(bytes.as_mut())
                .map_err(|_| Error::Rejected)?;
            let m = DevelopmentAuthority(bytes);
            let f = fixtures::restore(100, &m).map_err(|_| Error::Rejected)?;
            let principal = Principal {
                account: if slot == 0 {
                    [route; 32]
                } else {
                    [recipient(route); 32]
                },
                device: f.public.device_ref,
                generation: 2,
                enrollment: [0; 16],
            };
            public.push((principal, f.public));
            material.push(m);
        }
    }
    if let Some(setup) = setup {
        provision_public(setup, &mut public)?;
    }
    Ok((material, public))
}

// Reasons are fixed source literals; never include control input or identities.
fn rejected_check(reason: &'static str) -> Error {
    eprintln!("development host check failed: {reason}");
    Error::Rejected
}

fn control_number(field: &str) -> Result<usize, Error> {
    field.parse().map_err(|_| rejected_check("control number"))
}

fn control(
    server: &Server,
    senders: &mut [Client],
    receivers: &[(usize, Receiver)],
) -> Result<(), Error> {
    // Bounded control protocol; no payload, identity, address or keys in replies.
    let stdin = std::io::stdin();
    let mut reader = stdin.lock();
    loop {
        let mut bytes = Vec::new();
        reader
            .by_ref()
            .take(65)
            .read_until(b'\n', &mut bytes)
            .map_err(|_| Error::Rejected)?;
        if bytes.is_empty() {
            break;
        }
        if bytes.len() > 64 || bytes.last() != Some(&b'\n') {
            return Err(rejected_check("control framing"));
        }
        let line = std::str::from_utf8(&bytes).map_err(|_| Error::Rejected)?;
        let fields: Vec<_> = line.split_whitespace().collect();
        if fields == ["stop"] {
            break;
        }
        if fields == ["metrics"] {
            print_metrics()?;
        } else if fields == ["expire"] {
            expire_control(server)?;
        } else if let Some(ok) = device_control(server, &fields)? {
            println!("{{\"control_applied\":{ok}}}");
        } else if fields == ["clock"] {
            let t1 = monotonic_us();
            let t2 = monotonic_us();
            println!("{{\"t1_us\":{t1},\"t2_us\":{t2}}}");
        } else if fields == ["events"] {
            let events = receivers
                .iter()
                .map(|(i, r)| Ok(format!("[{},{}]", i, r.events()?)))
                .collect::<Result<Vec<_>, Error>>()?
                .join(",");
            println!("{{\"events\":[{}]}}", events);
        } else if let ["limits", limit] = fields.as_slice() {
            let limit = control_number(limit)?;
            if limit == 0 {
                return Err(Error::Rejected);
            }
            for (_, receiver) in receivers {
                receiver.set_limit(limit);
            }
            println!("{{\"configured\":true}}");
        } else if fields == ["counts"] {
            let mut counts = vec![0; 12];
            for (i, r) in receivers {
                *counts.get_mut(*i).ok_or(Error::Rejected)? = r.committed();
            }
            println!("{{\"committed\":{:?}}}", counts);
        } else if let ["activate", route] = fields.as_slice() {
            activate_control(senders, route)?;
        } else if let ["send", route, bucket] = fields.as_slice() {
            send_control(senders, route, bucket)?;
        } else if ["reconnect", "pause", "resume", "restart"]
            .iter()
            .any(|action| fields == [*action])
        {
            receiver_control(receivers, &fields)?;
        } else {
            return Err(Error::Rejected);
        }
        std::io::stdout().flush().map_err(|_| Error::Disconnected)?;
    }
    Ok(())
}

fn activate_control(senders: &mut [Client], route: &str) -> Result<(), Error> {
    let route = control_number(route)?;
    if !(1..=4).contains(&route) {
        return Err(Error::Rejected);
    }
    let sender = senders
        .get_mut(route.checked_sub(1).ok_or(Error::Rejected)?)
        .ok_or(Error::Rejected)?;
    sender
        .execute(Command::Reconnect)
        .map_err(|_| Error::Rejected)?;
    sender
        .execute(Command::Login)
        .map_err(|_| Error::Rejected)?;
    println!("{{\"activated\":true}}");
    Ok(())
}

fn receiver_control(receivers: &[(usize, Receiver)], fields: &[&str]) -> Result<(), Error> {
    let action = match *fields.first().ok_or(Error::Rejected)? {
        "reconnect" => 1,
        "pause" => 2,
        "resume" => 3,
        _ => 4,
    };
    let receipts = receivers
        .iter()
        .map(|(_, r)| r.action(action))
        .collect::<Result<Vec<_>, Error>>()?;
    for receipt in receipts {
        receipt
            .recv_timeout(Duration::from_secs(35))
            .map_err(|_| Error::Rejected)?;
    }
    println!("{{\"reconnected\":true}}");
    Ok(())
}

fn expire_control(server: &Server) -> Result<(), Error> {
    if !server.expire()? {
        return Err(Error::Rejected);
    }
    println!("{{\"injected_expiry_empty\":true}}");
    Ok(())
}

fn send_control(senders: &mut [Client], route: &str, bucket: &str) -> Result<(), Error> {
    let route = control_number(route)?;
    let bucket = control_number(bucket)?;
    if !(1..=4).contains(&route) || ![256, 1024, 4096, 8192, 16384].contains(&bucket) {
        return Err(Error::Rejected);
    }
    let start = std::time::Instant::now();
    let result = senders
        .get_mut(route.checked_sub(1).ok_or(Error::Rejected)?)
        .ok_or(Error::Rejected)?
        .execute(Command::Send(&"x".repeat(bucket)));
    let reply = result.as_ref().ok().map(|r| r.as_slice());
    let admitted = admission(reply);
    let answer = answer(reply);
    let (canary, seq) = send_metadata(reply)?;
    println!("{{\"admitted\":{admitted},\"answer\":\"{answer}\",\"seq\":{seq},\"canary\":\"{canary}\",\"submit_us\":{}}}",start.elapsed().as_micros());
    Ok(())
}

fn provision_public(
    store: &mut Store,
    records: &mut [(Principal, fixtures::PublicDeviceFixture)],
) -> Result<(), Error> {
    for (index, group) in records.chunks(4).enumerate() {
        let [(sender, _), (reader, _), (second, _), (third, _)] = group else {
            return Err(Error::Rejected);
        };
        let route = u8::try_from(index.checked_add(1).ok_or(Error::Rejected)?)
            .map_err(|_| Error::Rejected)?;
        let forward = sigrelay_relay_postgres::Direction {
            route: [route; 32],
            queue: [route.checked_add(20).ok_or(Error::Rejected)?; 32],
            sender: sender.account,
            recipient: reader.account,
            retention_ms: 86_400_000,
            context: [5; 32],
            item: [6; 48],
            key_id: [7; 32],
            indices: [0; 2],
            direction: 0x8300,
        };
        let reverse = sigrelay_relay_postgres::Direction {
            route: [route.checked_add(80).ok_or(Error::Rejected)?; 32],
            queue: [route.checked_add(90).ok_or(Error::Rejected)?; 32],
            sender: reader.account,
            recipient: sender.account,
            context: [8; 32],
            direction: 0x8301,
            ..forward
        };
        store.provision_pair((&forward, &device(*reader)), (&reverse, &device(*sender)))?;
        for principal in [second, third] {
            store.enroll(forward.queue, &device(*principal))?;
        }
    }
    for (principal, _) in records {
        *principal = store.bind_enrollment(*principal)?;
    }
    Ok(())
}

// Unknown native/transport outcomes must never become definite rejections.
fn admission(reply: Option<&[u8]>) -> &'static str {
    match reply
        .and_then(|r| r.get(4..8))
        .and_then(|b| b.try_into().ok())
        .map(u32::from_le_bytes)
    {
        Some(2) => "true",
        Some(3..=5) => "false",
        _ => "null",
    }
}
fn answer(reply: Option<&[u8]>) -> &'static str {
    match reply
        .and_then(|r| r.get(4..8))
        .and_then(|b| b.try_into().ok())
        .map(u32::from_le_bytes)
    {
        Some(2) => "admitted",
        Some(3) => "stale_refresh",
        Some(4) => "try_later",
        Some(5) => "rejected",
        _ => "unknown",
    }
}
#[cfg(test)]
mod tests;

fn print_metrics() -> Result<(), Error> {
    let m = metrics_lock();
    if m.failed {
        return Err(Error::Rejected);
    }
    println!("{{\"sent\":{},\"received\":{},\"attempts\":{},\"connected\":{},\"closed\":{},\"commits\":{},\"commit_us\":{},\"encrypt_n\":{},\"encrypt_us\":{},\"decrypt_n\":{},\"decrypt_us\":{}}}",m.sent,m.received,m.attempts,m.connected,m.closed,m.commits,m.commit_us,m.encrypt_n,m.encrypt_us,m.decrypt_n,m.decrypt_us);
    Ok(())
}
fn device_control(server: &Server, fields: &[&str]) -> Result<Option<bool>, Error> {
    Ok(match fields {
        ["generation", index, value] => Some(match index.parse().ok().zip(value.parse().ok()) {
            Some((i, g)) => server.control(i, Some(g))?,
            None => false,
        }),
        ["remove", index] => Some(match index.parse().ok() {
            Some(i) => server.control(i, None)?,
            None => false,
        }),
        _ => None,
    })
}
fn send_metadata(reply: Option<&[u8]>) -> Result<(String, u64), Error> {
    let Some(reply) = reply else {
        return Ok((String::new(), 0));
    };
    let canary = reply
        .get(8..40)
        .ok_or(Error::Rejected)?
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let seq = u64::from_le_bytes(
        reply
            .get(40..48)
            .ok_or(Error::Rejected)?
            .try_into()
            .map_err(|_| Error::Rejected)?,
    );
    Ok((canary, seq))
}
