//! Development-only loopback control channel; no raw host events leave the CLI.
use sigrelay_bridge::host::{Command, Host};
use sigrelay_bridge::AbiStatus as E;
use sigrelay_native::host::reference_fixture;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, SocketAddrV4, TcpStream};
use std::time::{Duration, Instant};

fn sample(host: &mut impl Host, ordinal: u64, bucket: usize) -> Result<String, E> {
    let text = "x".repeat(bucket);
    let start = Instant::now();
    let sent = host.execute(Command::Send(&text))?;
    let admitted = sent.get(4..8) == Some(&2u32.to_le_bytes());
    let admission_us = start.elapsed().as_micros();
    let received = host.execute(Command::Fetch)?;
    let processed = received.get(2..4) == Some(&3u16.to_le_bytes())
        && received.get(4..8) == Some(&6u32.to_le_bytes())
        && received.get(64..) == Some(text.as_bytes());
    let completed_us = start.elapsed().as_micros();
    Ok(format!(
        "{{\"ordinal\":{ordinal},\"admitted\":{admitted},\"processed\":{processed},\"admission_us\":{admission_us},\"completed_us\":{completed_us}}}\n"
    ))
}

pub fn run(port: &str) -> Result<(), E> {
    let port = port.parse::<u16>().map_err(|_| E::Rejected)?;
    if port == 0 {
        return Err(E::Rejected);
    }
    let stream = TcpStream::connect_timeout(
        &SocketAddrV4::new(Ipv4Addr::LOCALHOST, port).into(),
        Duration::from_secs(3),
    )
    .map_err(|_| E::Unavailable)?;
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .map_err(|_| E::Unavailable)?;
    stream
        .set_write_timeout(Some(Duration::from_secs(5)))
        .map_err(|_| E::Unavailable)?;
    let mut host = reference_fixture::memory::sender()?;
    let mut reader = BufReader::new(stream);
    let start = Instant::now();
    let result = (|| {
        // Smoke mode only. Duration, workload and line length all bounded.
        for _ in 0..128 {
            if start.elapsed() > Duration::from_secs(30) {
                return Err(E::Unavailable);
            }
            let mut bytes = Vec::new();
            reader
                .by_ref()
                .take(65)
                .read_until(b'\n', &mut bytes)
                .map_err(|_| E::Unavailable)?;
            if bytes == b"stop\n" {
                return Ok(());
            }
            if bytes.len() > 64 || bytes.last() != Some(&b'\n') {
                return Err(E::Rejected);
            }
            if bytes == b"clock\n" {
                let t1 = start.elapsed().as_micros();
                let t2 = start.elapsed().as_micros();
                let reply = format!("{{\"t1_us\":{t1},\"t2_us\":{t2}}}\n");
                reader
                    .get_mut()
                    .write_all(reply.as_bytes())
                    .map_err(|_| E::Unavailable)?;
                continue;
            }
            let line = std::str::from_utf8(&bytes).map_err(|_| E::Rejected)?;
            let fields = line.split_whitespace().collect::<Vec<_>>();
            let [op, ordinal, bucket] = fields.as_slice() else {
                return Err(E::Rejected);
            };
            if *op != "sample" {
                return Err(E::Rejected);
            }
            let ordinal = ordinal.parse::<u64>().map_err(|_| E::Rejected)?;
            let bucket = bucket.parse::<usize>().map_err(|_| E::Rejected)?;
            if ![256, 1024, 4096, 8192, 16384].contains(&bucket) {
                return Err(E::Rejected);
            }
            let reply = sample(&mut host, ordinal, bucket)?;
            reader
                .get_mut()
                .write_all(reply.as_bytes())
                .map_err(|_| E::Unavailable)?;
        }
        Err(E::Rejected)
    })();
    host.close();
    result
}
