//! Edge subprocess bootstrap carries verified public records only. No client keys.
use super::*;
use std::io::{BufReader, Read, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command as Process, Stdio};
pub(super) struct Server {
    pub address: std::net::SocketAddr,
    pub cert: rustls::pki_types::CertificateDer<'static>,
    child: Mutex<Child>,
    io: Mutex<(ChildStdin, BufReader<ChildStdout>)>,
}
fn line(reader: &mut impl BufRead) -> Result<String, Error> {
    let mut bytes = Vec::new();
    reader
        .by_ref()
        .take(8193)
        .read_until(b'\n', &mut bytes)
        .map_err(|_| Error::Rejected)?;
    if bytes.len() > 8192 || bytes.last() != Some(&b'\n') {
        return Err(rejected_check("edge control framing"));
    }
    String::from_utf8(bytes).map_err(|_| Error::Rejected)
}
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn unhex(value: &str) -> Result<Vec<u8>, Error> {
    if value.len() % 2 != 0 || value.len() > 8192 {
        return Err(rejected_check("bootstrap hex length"));
    }
    value
        .as_bytes()
        .chunks_exact(2)
        .map(|v| {
            u8::from_str_radix(std::str::from_utf8(v).map_err(|_| Error::Rejected)?, 16)
                .map_err(|_| Error::Rejected)
        })
        .collect()
}
impl Server {
    pub fn start(config: HostConfig, public: Public, backend: &str) -> Result<Self, Error> {
        let child = Process::new(std::env::current_exe().map_err(|_| Error::Rejected)?)
            .arg("--edge")
            .arg(config.socket)
            .arg(config.port.to_string())
            .arg(config.role)
            .arg(backend)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(|_| Error::Rejected)?;
        let mut child = ChildGuard(Some(child));
        let process = child.0.as_mut().ok_or(Error::Rejected)?;
        let mut input = process.stdin.take().ok_or(Error::Rejected)?;
        for (p, f) in public.records.iter() {
            input.write_all(&p.account).map_err(|_| Error::Rejected)?;
            input.write_all(&p.device).map_err(|_| Error::Rejected)?;
            input
                .write_all(&f.predecessor.keyset_id)
                .map_err(|_| Error::Rejected)?;
            input
                .write_all(&f.predecessor.public_key)
                .map_err(|_| Error::Rejected)?;
            input
                .write_all(&(f.rotation_certificate.len() as u32).to_be_bytes())
                .map_err(|_| Error::Rejected)?;
            input
                .write_all(&f.rotation_certificate)
                .map_err(|_| Error::Rejected)?;
        }
        input.flush().map_err(|_| Error::Rejected)?;
        let mut output = BufReader::new(process.stdout.take().ok_or(Error::Rejected)?);
        let ready = line(&mut output)?;
        let parts: Vec<_> = ready.split_whitespace().collect();
        if parts.len() != 2 {
            return Err(rejected_check("edge bootstrap fields"));
        }
        let address: std::net::SocketAddr = parts
            .first()
            .ok_or(Error::Rejected)?
            .parse()
            .map_err(|_| Error::Rejected)?;
        if !address.ip().is_loopback() {
            return Err(rejected_check("loopback edge required"));
        }
        let cert =
            rustls::pki_types::CertificateDer::from(unhex(parts.get(1).ok_or(Error::Rejected)?)?);
        Ok(Self {
            address,
            cert,
            child: Mutex::new(child.0.take().ok_or(Error::Rejected)?),
            io: Mutex::new((input, output)),
        })
    }
    pub fn pid(&self) -> Result<u32, Error> {
        Ok(self.child.lock().map_err(|_| Error::Rejected)?.id())
    }
    pub fn control(&self, index: usize, generation: Option<u64>) -> Result<bool, Error> {
        let mut io = self.io.lock().map_err(|_| Error::Rejected)?;
        if let Some(value) = generation {
            writeln!(io.0, "generation {index} {value}").map_err(|_| Error::Rejected)?;
        } else {
            writeln!(io.0, "remove {index}").map_err(|_| Error::Rejected)?;
        }
        io.0.flush().map_err(|_| Error::Rejected)?;
        Ok(line(&mut io.1)? == "applied\n")
    }
    pub fn expire(&self) -> Result<bool, Error> {
        let mut io = self.io.lock().map_err(|_| Error::Rejected)?;
        io.0.write_all(b"expire\n").map_err(|_| Error::Rejected)?;
        io.0.flush().map_err(|_| Error::Rejected)?;
        Ok(line(&mut io.1)? == "empty\n")
    }
}
impl Server {
    pub fn shutdown(&mut self) -> Result<(), Error> {
        if let Ok(io) = self.io.get_mut() {
            let _ = io.0.write_all(b"stop\n");
            let _ = io.0.flush();
        }
        let child = self.child.get_mut().unwrap_or_else(|p| p.into_inner());
        let end = std::time::Instant::now().checked_add(Duration::from_secs(10));
        loop {
            match child.try_wait() {
                Ok(Some(status)) => {
                    return if status.success() {
                        Ok(())
                    } else {
                        Err(Error::Disconnected)
                    }
                }
                Ok(None) => {}
                Err(_) => break,
            }
            if end.is_none_or(|end| std::time::Instant::now() >= end) {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        let _ = child.kill();
        let _ = child.wait();
        Err(Error::Disconnected)
    }
}
impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}
// Before bootstrap completes, any failure still kills and reaps the owned child.
struct ChildGuard(Option<Child>);
impl Drop for ChildGuard {
    fn drop(&mut self) {
        if let Some(child) = &mut self.0 {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}
pub(super) fn serve(args: &[String]) -> Result<(), Error> {
    if args.len() != 4 {
        return Err(Error::Rejected);
    }
    let config = HostConfig {
        socket: args.first().ok_or(Error::Rejected)?.clone().into(),
        port: args
            .get(1)
            .ok_or(Error::Rejected)?
            .parse()
            .map_err(|_| Error::Rejected)?,
        role: args.get(2).ok_or(Error::Rejected)?.clone(),
        time: Arc::default(),
    };
    let stdin = std::io::stdin();
    let mut reader = stdin.lock();
    let mut public = read_public(&mut reader)?;
    let mut setup = if *args.get(3).ok_or(Error::Rejected)? == "postgres" {
        Some(config.maintenance_store()?)
    } else {
        if *args.get(3).ok_or(Error::Rejected)? != "reference" {
            return Err(Error::Rejected);
        }
        None
    };
    if let Some(store) = setup.as_mut() {
        store.initialize().map_err(|_| Error::Rejected)?;
        provision_public(
            store,
            Arc::get_mut(&mut public.records).ok_or(Error::Rejected)?,
        )?;
    }
    let backend = backend::Backend::new(config, public.clone(), setup)?;
    let mut server = server::LocalServer::start(public, backend)?;
    println!("{} {}", server.address, hex(server.cert.as_ref()));
    std::io::stdout().flush().map_err(|_| Error::Rejected)?;
    for _ in 0..8 {
        let mut bytes = Vec::new();
        reader
            .by_ref()
            .take(65)
            .read_until(b'\n', &mut bytes)
            .map_err(|_| Error::Rejected)?;
        if bytes.is_empty() || bytes == b"stop\n" {
            break;
        }
        host_control(&server, &bytes)?;
        std::io::stdout().flush().map_err(|_| Error::Rejected)?;
    }
    server.shutdown()
}

fn host_control(server: &server::LocalServer, bytes: &[u8]) -> Result<(), Error> {
    if bytes.len() > 64 || bytes.last() != Some(&b'\n') {
        return Err(Error::Rejected);
    }
    let fields: Vec<_> = std::str::from_utf8(bytes)
        .map_err(|_| Error::Rejected)?
        .split_whitespace()
        .collect();
    if fields == ["expire"] {
        if !server.expire()? {
            return Err(Error::Rejected);
        }
        println!("empty");
    } else {
        let ok = match fields.as_slice() {
            ["generation", index, value] => index
                .parse()
                .ok()
                .zip(value.parse().ok())
                .is_some_and(|(i, g)| server.control(i, Some(g))),
            ["remove", index] => index.parse().ok().is_some_and(|i| server.control(i, None)),
            _ => false,
        };
        println!("{}", if ok { "applied" } else { "refused" });
    }
    Ok(())
}

fn read_public(reader: &mut impl Read) -> Result<Public, Error> {
    let mut records = Vec::new();
    for _ in 0..16 {
        let mut account = [0; 32];
        let mut device = [0; 32];
        let mut keyset = [0; 32];
        let mut key = [0; 1988];
        let mut size = [0; 4];
        reader
            .read_exact(&mut account)
            .map_err(|_| Error::Rejected)?;
        reader
            .read_exact(&mut device)
            .map_err(|_| Error::Rejected)?;
        reader
            .read_exact(&mut keyset)
            .map_err(|_| Error::Rejected)?;
        reader.read_exact(&mut key).map_err(|_| Error::Rejected)?;
        reader.read_exact(&mut size).map_err(|_| Error::Rejected)?;
        let size = u32::from_be_bytes(size) as usize;
        if size > 16384 {
            return Err(Error::Rejected);
        }
        let mut certificate = vec![0; size];
        reader
            .read_exact(&mut certificate)
            .map_err(|_| Error::Rejected)?;
        let predecessor = AuthPin::proto_fixture_generation_one(
            device,
            keyset,
            key,
            sigrelay_relay_interface::boundary(),
        )
        .map_err(|_| Error::Rejected)?;
        let (share, auth) = sigrelay_crypto::login::rotation::verify(
            &certificate,
            &predecessor,
            1,
            sigrelay_relay_interface::boundary(),
        )
        .map_err(|_| Error::Rejected)?;
        records.push((
            Principal {
                account,
                device,
                generation: 2,
                enrollment: [0; 16],
            },
            fixtures::PublicDeviceFixture {
                account_id: account,
                device_ref: device,
                enabled: true,
                messaging_participation: true,
                relationship_control: true,
                share,
                auth,
                predecessor,
                rotation_certificate: certificate,
            },
        ));
    }
    Ok(Public {
        records: Arc::new(records),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn malformed_bootstrap_input_is_rejected() {
        for text in ["0", "zz", "é", "\0\0"] {
            assert!(unhex(text).is_err());
        }
        assert!(unhex(&"00".repeat(4097)).is_err());
        assert!(unhex("00ff").is_ok_and(|v| v == [0, 255]));
        assert!(line(&mut &b"truncated"[..]).is_err());
        assert!(line(&mut &b"ready\n"[..]).is_ok_and(|s| s == "ready\n"));
    }
}
