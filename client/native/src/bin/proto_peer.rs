#![forbid(unsafe_code)]
//! Separate memory-only native endpoint. Private authority never leaves this process.
use rustls::pki_types::CertificateDer;
use sigrelay_bridge::{host::Command, AbiStatus as E};
use sigrelay_native::{
    benchmark::Observed,
    host::{
        network::{self, Deferred},
        EventKind, Outcome,
    },
    lifecycle::network::{generate, Association, Setup},
};
use sigrelay_session_public::{Record, TimedInput};
use sigrelay_store::{
    network_authority::{Descriptor, NetworkAuthority, Phase, Side},
    InMemory, Snapshot,
};
use std::io::{Read, Write};
mod peer_workload;
fn blob(r: &mut impl Read, max: usize) -> Result<Vec<u8>, E> {
    let mut b = [0; 4];
    r.read_exact(&mut b).map_err(|_| E::Rejected)?;
    let n = usize::try_from(u32::from_be_bytes(b)).map_err(|_| E::Rejected)?;
    if n == 0 || n > max {
        return Err(E::Rejected);
    }
    let mut b = vec![0; n];
    r.read_exact(&mut b).map_err(|_| E::Rejected)?;
    Ok(b)
}
fn setup(
    input: &mut impl Read,
) -> Result<
    (
        NetworkAuthority,
        std::net::SocketAddr,
        CertificateDer<'static>,
    ),
    E,
> {
    let mut bytes = [0; 2];
    input.read_exact(&mut bytes).map_err(|_| E::Rejected)?;
    let port = u16::from_be_bytes(bytes);
    let ca = CertificateDer::from(blob(input, 16384)?);
    let address = (std::net::Ipv4Addr::LOCALHOST, port).into();
    // Selected descriptors exist before the phone APK/authority. Emit P1's
    // public receive key before waiting for P0, so trust/config can be compiled.
    let mut descriptor = || -> Result<Descriptor, E> {
        let d = sigrelay_session_public::Descriptor::decode(&blob(input, 116)?)
            .map_err(|_| E::Rejected)?;
        Ok(Descriptor {
            context: d.context,
            direction: d.direction,
            item: d.item,
            key_id: d.key_id,
            slot: d.slot,
        })
    };
    let outgoing = descriptor()?;
    let incoming = descriptor()?;
    let mut ids = [0; 128];
    getrandom::fill(&mut ids).map_err(|_| E::Unavailable)?;
    let id = |a, b| {
        ids.get(a..b)
            .ok_or(E::Rejected)?
            .try_into()
            .map_err(|_| E::Rejected)
    };
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|_| E::Unavailable)?;
    let mut a = generate(Setup {
        association: Association {
            session: id(0, 32)?,
            config: network::config_digest(address, ca.as_ref())?,
            side: Side::P1,
        },
        outgoing,
        incoming,
        route: id(64, 96)?,
        queue: id(96, 128)?,
        certificate_at: u64::try_from(now.as_millis()).map_err(|_| E::Unavailable)?,
    })
    .map_err(|_| E::Rejected)?;
    let public = network::public(&a)?;
    public
        .write(&mut std::io::stdout())
        .map_err(|_| E::Rejected)?;
    std::io::stdout().flush().map_err(|_| E::Unavailable)?;
    let phone = Record::read(input).map_err(|_| E::Rejected)?;
    network::check_peer(&a, &phone)?;
    a.peer_receive_public = Some(phone.receive_public);
    a.phase = Phase::Ready;
    Ok((a, address, ca))
}
fn run() -> Result<(), E> {
    let mut input =
        TimedInput::stdin(sigrelay_session_public::SETUP_WINDOW).map_err(|_| E::Unavailable)?;
    let (a, address, ca) = setup(&mut input)?;
    let sender = InMemory::new(
        Snapshot::empty(a.outgoing.context, a.outgoing.direction).map_err(|_| E::Rejected)?,
    )
    .map_err(|_| E::Rejected)?;
    let receiver = InMemory::new(
        Snapshot::empty(a.incoming.context, a.incoming.direction).map_err(|_| E::Rejected)?,
    )
    .map_err(|_| E::Rejected)?;
    let opened = std::time::Instant::now();
    let mut host = network::open(&a, sender, receiver, Deferred::bound(&a, address, ca)?)?;
    let open_us = sigrelay_native::benchmark::micros(opened)?;
    serve(&mut host, &mut input, open_us)
}

fn serve(host: &mut impl Observed, input: &mut TimedInput, open_us: u64) -> Result<(), E> {
    // Fixed opcodes, aggregate booleans only. No text, identifiers or raw errors.
    input.session().map_err(|_| E::Unavailable)?;
    loop {
        let mut op = [0; 1];
        if input.read(&mut op).map_err(|_| E::Unavailable)? == 0 {
            break;
        }
        if op == [5] {
            peer_workload::run(host, input, open_us)?;
            break;
        }
        let c = match op {
            [0] => break,
            [1] => Command::Login,
            [2] => Command::Send("synthetic peer message"),
            [3] => Command::Fetch,
            [4] => Command::Reconnect,
            _ => return Err(E::Rejected),
        };
        let r = match host.execute(c) {
            Ok(r) => r,
            Err(e) => {
                std::io::stdout()
                    .write_all(&[0, 0, 0])
                    .and_then(|()| std::io::stdout().flush())
                    .map_err(|_| E::Unavailable)?;
                return Err(e);
            }
        };
        let kind = r.get(2..4).ok_or(E::Rejected)?;
        let outcome = r.get(4..8).ok_or(E::Rejected)?;
        let reply = [
            1,
            u8::from(kind == (EventKind::Message as u16).to_le_bytes()),
            u8::from(outcome == (Outcome::Admitted as u32).to_le_bytes()),
        ];
        std::io::stdout()
            .write_all(&reply)
            .and_then(|()| std::io::stdout().flush())
            .map_err(|_| E::Unavailable)?;
    }
    host.close();
    Ok(())
}
fn main() {
    if std::env::args().nth(1).as_deref() == Some("--validate-public") {
        let result = Record::read(&mut std::io::stdin());
        if result.is_ok() {
            println!("PUBLIC_VALID");
        } else {
            std::process::exit(1);
        }
        return;
    }
    if run().is_err() {
        eprintln!("native peer failed");
        std::process::exit(1);
    }
}
