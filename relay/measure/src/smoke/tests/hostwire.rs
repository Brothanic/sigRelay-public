use super::*;
use sigrelay_crypto::login::client::open_challenge;
use sigrelay_relay_conformance::suite;
use sigrelay_relay_interface::{Operation, RelayPort, Request, MESSAGES};
use std::process::Command as Process;

#[path = "../../../../postgres/tests/support/listener.rs"]
mod listener;

struct Cluster(
    Vec<String>,
    #[allow(dead_code, reason = "holds the reserved port through teardown")] listener::PortGuard,
);
impl Cluster {
    fn command(action: &str) -> Process {
        let mut c = Process::new("python3");
        c.args([
            concat!(env!("CARGO_MANIFEST_DIR"), "/../postgres/cluster.py"),
            action,
        ]);
        c
    }
    fn new() -> Self {
        let _serial = listener::serial();
        let (guard, address) = listener::PortGuard::reserve();
        let result = Self::command("start-lines")
            .arg(address.port().to_string())
            .output()
            .unwrap();
        assert!(result.status.success(), "host test cluster start failed");
        Self(
            String::from_utf8(result.stdout)
                .unwrap()
                .lines()
                .map(str::to_owned)
                .collect(),
            guard,
        )
    }
    fn config(&self) -> HostConfig {
        HostConfig {
            socket: self.0[1].clone().into(),
            port: self.0[2].parse().unwrap(),
            role: "relay_maintenance".into(),
            time: Arc::default(),
        }
    }
}
impl Drop for Cluster {
    fn drop(&mut self) {
        let _serial = listener::serial();
        let result = Self::command("destroy")
            .args([&self.0[0], &self.0[2]])
            .status();
        if !result.is_ok_and(|status| status.success()) {
            if std::thread::panicking() {
                eprintln!("host test cluster cleanup failed during test unwind");
            } else {
                panic!("host test cluster cleanup failed");
            }
        }
    }
}
fn port(server: &server::LocalServer, material: &DevelopmentAuthority) -> Transport {
    let mut p = Transport::new(
        server.address,
        rustls::pki_types::ServerName::try_from("localhost").unwrap(),
        server.cert.clone(),
    )
    .unwrap();
    let f = fixtures::restore(100, material).unwrap();
    let r = suite::request(
        Operation::LoginChallenge,
        &[&suite::reference(0x9607, f.public.device_ref)],
    );
    let budget = sigrelay_native::login::AttemptBudget::start().unwrap();
    let response = p.exchange(Request::decode(MESSAGES, &r).unwrap()).unwrap();
    let proof = open_challenge(
        &response.as_bytes()[96..],
        &f.public.share,
        &f.share_private,
        budget.elapsed_ms().unwrap(),
        sigrelay_relay_interface::boundary(),
    )
    .unwrap()
    .proof(
        &f.signer,
        &f.public.auth,
        &p.exporter().unwrap(),
        budget.elapsed_ms().unwrap(),
        sigrelay_relay_interface::boundary(),
    )
    .unwrap();
    budget.elapsed_ms().unwrap();
    let r = suite::request(Operation::Login, &[&proof]);
    assert!(
        p.exchange(Request::decode(MESSAGES, &r).unwrap())
            .unwrap()
            .as_bytes()[88..90]
            == 0x9200u16.to_be_bytes()
    );
    budget.elapsed_ms().unwrap();
    p
}
/// Subscribes from 0 on `route`'s queue. Its first push is the retained `backlog` (that many
/// entries) if any; an idle subscription pushes nothing (V2-RELAY-039, RELAY-A6B). The idle polls
/// also let the edge run its first FETCH before the caller acts.
fn subscribe(p: &mut Transport, route: u8, backlog: usize) -> sigrelay_relay_interface::StreamId {
    let r = suite::fetch(Operation::Subscribe, [route + 20; 32], 0, 64);
    let stream = p.subscribe(Request::decode(MESSAGES, &r).unwrap()).unwrap();
    if backlog > 0 {
        let page = push(p, stream, Duration::from_secs(3)).unwrap().unwrap();
        assert!(suite::entries(page.as_bytes()).len() == 1 + 2 * backlog);
    }
    for _ in 0..3 {
        assert!(p.next_page(stream).unwrap().is_none());
    }
    stream
}
/// The next push or error: `next_page` may first return `None` (a bounded idle poll).
fn push(
    p: &mut Transport,
    stream: sigrelay_relay_interface::StreamId,
    bound: Duration,
) -> Result<Option<sigrelay_relay_interface::Response>, Error> {
    let start = std::time::Instant::now();
    loop {
        match p.next_page(stream) {
            Ok(None) if start.elapsed() < bound => {}
            other => return other,
        }
    }
}

#[test]
fn both_storage_adapters_keep_expired_custody_and_replay_hidden_after_setback() {
    use sigrelay_relay_interface::storage::{Admission, Input, Read, Storage};

    // Both labelled measurement adapters use the shared FixtureClock. Memory's
    // clock alone can move backward and expose unswept rows. PostgreSQL uses
    // the injected clock here, so its production clock needs separate coverage.
    let cluster = Cluster::new();
    let pg = cluster.config();
    let mut setup = pg.maintenance_store().unwrap();
    setup.initialize().unwrap();
    let (_, records) = provision(Some(&mut setup)).unwrap();
    let sender = records[0].0;
    let reader = records[1].0;
    let public = Public {
        records: Arc::new(records),
    };
    for (config, setup) in [(cluster.config(), None), (pg, Some(setup))] {
        let time = config.time.clone();
        let mut backend = backend::Backend::new(config, public.clone(), setup).unwrap();
        let (mut writer, _) = backend.connection().unwrap();
        let (mut observer, _) = backend.connection().unwrap();
        let limits = sigrelay_relay_conformance::limits::unmetered();
        let envelope = suite::envelope_attempt(1, 1, time.now() + 50_000);
        let submit = |envelope| {
            Input::Submit(Admission {
                account: sender.account,
                device: sender.device,
                generation: sender.generation,
                enrollment: sender.enrollment,
                route: [1; 32],
                envelope,
                quota: sigrelay_relay_interface::rate::RouteQuota::new(&limits, [1; 32]),
            })
        };
        let fetch = || {
            Input::Fetch(Read {
                principal: reader,
                queue: [21; 32],
                after: 0,
                limit: 1,
            })
        };
        let admitted = writer.execute(submit(&envelope)).unwrap();
        assert_eq!(admitted[0][24..26], 0x9201u16.to_be_bytes());
        assert!(writer.execute(submit(&envelope)).unwrap() == admitted);
        assert_eq!(observer.execute(fetch()).unwrap().len(), 3);
        time.offset.store(86_800_000, Ordering::SeqCst);
        assert_eq!(observer.execute(fetch()).unwrap().len(), 1);
        time.offset.store(0, Ordering::SeqCst);
        assert_eq!(writer.execute(fetch()).unwrap().len(), 1);
        let refused = writer.execute(submit(&envelope)).unwrap();
        assert_eq!(refused[0][24..26], 0x9204u16.to_be_bytes());

        let cutoff = time.now();
        // Move the wall sample past the plateau without waiting a day.
        let catchup_offset = cutoff.saturating_sub(clock()) + 100_000;
        time.offset.store(catchup_offset, Ordering::SeqCst);
        // That much wall time also brings maintenance rounds, which assign the new
        // custody windows.
        backend.round().unwrap();
        let fresh = suite::envelope_attempt(2, 2, time.now() + 50_000);
        let admitted = writer.execute(submit(&fresh)).unwrap();
        assert_eq!(admitted[0][24..26], 0x9201u16.to_be_bytes());
        let page = observer.execute(fetch()).unwrap();
        assert_eq!(page.len(), 3);
        // The sequenced entry ends with the server's admission timestamp.
        let admitted_at = u64::from_be_bytes(*page[1].last_chunk::<8>().unwrap());
        assert!(admitted_at > cutoff);
        backend.retire(writer).unwrap();
        backend.retire(observer).unwrap();
    }
}

#[test]
fn host_controls_wake_only_affected_streams_before_real_heartbeat() {
    let cluster = Cluster::new();
    let config = cluster.config();
    let mut setup = config.maintenance_store().unwrap();
    setup.initialize().unwrap();
    let (material, records) = provision(Some(&mut setup)).unwrap();
    let public = Public {
        records: Arc::new(records),
    };
    let backend = backend::Backend::new(config, public.clone(), Some(setup)).unwrap();
    let mut server = server::LocalServer::start(public, backend).unwrap();
    assert!(!server.control(16, Some(3)));
    assert!(!server.control(1, Some(2)));
    assert!(!server.control(1, Some(1)));
    let mut sender = Factory::at(server.address, server.cert.clone(), &material[0], 1)
        .unwrap()
        .open()
        .unwrap();
    let mut affected = port(&server, &material[1]);
    let stream = subscribe(&mut affected, 1, 0);
    let mut foreign = port(&server, &material[5]);
    let other = subscribe(&mut foreign, 2, 0);
    let (tx, rx) = std::sync::mpsc::channel();
    let reader = std::thread::spawn(move || {
        let page = push(&mut foreign, other, Duration::from_secs(30));
        let _ = tx.send(page);
        foreign.disconnect();
    });
    let start = std::time::Instant::now();
    let sent = sender.execute(Command::Send("host wake")).unwrap();
    assert!(admission(Some(&sent)) == "true");
    let page = push(&mut affected, stream, Duration::from_secs(3))
        .unwrap()
        .unwrap();
    assert!(suite::entries(page.as_bytes()).len() == 3);
    assert!(start.elapsed() < Duration::from_secs(3));
    assert!(matches!(
        rx.recv_timeout(Duration::from_millis(500)),
        Err(std::sync::mpsc::RecvTimeoutError::Timeout)
    ));
    for (index, generation) in [(1, Some(3)), (2, None)] {
        if generation.is_none() {
            affected = port(&server, &material[2]);
        }
        let active = if generation.is_none() {
            // The "host wake" envelope is this new device's backlog.
            subscribe(&mut affected, 1, 1)
        } else {
            stream
        };
        let start = std::time::Instant::now();
        assert!(server.control(index, generation));
        let refusal = push(&mut affected, active, Duration::from_secs(3))
            .unwrap()
            .unwrap();
        assert!(refusal.as_bytes()[88..90] == 0x9204u16.to_be_bytes());
        assert!(matches!(
            affected.next_page(active),
            Err(Error::StreamEnded)
        ));
        assert!(start.elapsed() < Duration::from_secs(3));
        assert!(matches!(
            rx.recv_timeout(Duration::from_millis(500)),
            Err(std::sync::mpsc::RecvTimeoutError::Timeout)
        ));
    }
    // The host retains the last applied generation, not just the fixture start.
    assert!(!server.control(1, Some(3)));
    assert!(server.control(1, Some(4)));
    assert!(!server.control(1, Some(3)));
    // Release the foreign reader with its own queue's append. Assert delivery
    // before teardown; TLS close/session retirement is outside the timing bound.
    let mut other_sender = Factory::at(server.address, server.cert.clone(), &material[4], 2)
        .unwrap()
        .open()
        .unwrap();
    other_sender
        .execute(Command::Send("foreign release"))
        .unwrap();
    assert!(rx
        .recv_timeout(Duration::from_secs(3))
        .unwrap()
        .unwrap()
        .is_some());
    reader.join().unwrap();
    sender.close();
    other_sender.close();
    drop(sender);
    drop(other_sender);
    drop(affected);
    server.shutdown().unwrap();
}
