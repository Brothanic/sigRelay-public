#![forbid(unsafe_code)]
//! Mac reference smoke sender. No persistence, listener or real account input.
use sigrelay_bridge::host::{Command, Host};
use sigrelay_native::host::reference_fixture;
#[path = "proto_sender/measure.rs"]
mod measure;
fn run() -> Result<(), sigrelay_bridge::AbiStatus> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if let [mode, port] = args.as_slice() {
        if mode == "--reference-measure" {
            return measure::run(port);
        }
    }
    if std::env::args().skip(1).collect::<Vec<_>>() != ["--reference-smoke"] {
        return Err(sigrelay_bridge::AbiStatus::Unsupported);
    }
    let mut host = reference_fixture::memory::sender()?;
    let sent = host.execute(Command::Send("synthetic Mac reference message"))?;
    if sent.get(4..8) != Some(&2u32.to_le_bytes()) {
        return Err(sigrelay_bridge::AbiStatus::Rejected);
    }
    let received = host.execute(Command::Fetch)?;
    if received.get(2..4) != Some(&3u16.to_le_bytes()) {
        return Err(sigrelay_bridge::AbiStatus::Rejected);
    }
    host.close();
    println!("PROTO memory-only reference send/receive PASS; no TLS login or engine qualification");
    Ok(())
}
fn main() {
    if run().is_err() {
        eprintln!("reference smoke failed; use --reference-smoke (synthetic memory-only data)");
        std::process::exit(1);
    }
}
