use sigrelay_crypto::login::{rotation, AuthPin, SharePin};
use sigrelay_relay_interface::{boundary, storage::Principal, Error};
use sigrelay_wire::SelectedWireProfile as P;
use std::io::{Read, Write};
use zeroize::Zeroizing;
pub const MAX_RECORD: usize = 16384;
#[derive(Clone, Eq, PartialEq)]
pub struct Descriptor {
    pub context: [u8; 32],
    pub direction: u16,
    pub item: [u8; 48],
    pub key_id: [u8; 32],
    pub slot: u16,
}
impl Descriptor {
    pub fn encode(&self) -> Result<Vec<u8>, Error> {
        self.validate()?;
        let mut b = self.context.to_vec();
        b.extend(self.direction.to_be_bytes());
        b.extend(self.item);
        b.extend(self.key_id);
        b.extend(self.slot.to_be_bytes());
        Ok(b)
    }
    pub fn decode(b: &[u8]) -> Result<Self, Error> {
        if b.len() != 116 {
            return Err(Error::Rejected);
        }
        let mut r = Reader(b);
        let d = Self {
            context: r.array()?,
            direction: u16::from_be_bytes(r.array()?),
            item: r.array()?,
            key_id: r.array()?,
            slot: u16::from_be_bytes(r.array()?),
        };
        d.validate()?;
        Ok(d)
    }
    pub fn validate(&self) -> Result<(), Error> {
        if ![0x8300, 0x8301].contains(&self.direction) || self.slot != 0 {
            return Err(Error::Rejected);
        }
        for id in [&self.context[..], &self.item, &self.key_id] {
            nonzero(id)?;
        }
        Ok(())
    }
}
/// No private authority, PSK, login secret, proof or history can be represented.
pub struct Record {
    pub account: [u8; 32],
    pub device: [u8; 32],
    pub enabled: bool,
    pub messaging: bool,
    pub control: bool,
    pub generation: u64,
    pub predecessor: AuthPin,
    pub certificate: Vec<u8>,
    pub incoming: Descriptor,
    pub receive_public: [u8; 1216],
    pub route: [u8; 32],
    pub queue: [u8; 32],
}
fn nonzero(b: &[u8]) -> Result<(), Error> {
    if b.iter().all(|v| *v == 0) {
        Err(Error::Rejected)
    } else {
        Ok(())
    }
}
impl Record {
    pub fn pins(&self) -> Result<(SharePin, AuthPin), Error> {
        for id in [&self.account, &self.device, &self.route, &self.queue] {
            nonzero(id)?;
        }
        self.incoming.validate()?;
        if !self.enabled
            || !self.messaging
            || !self.control
            || self.generation != 2
            || self.predecessor.device != self.device
            || self.predecessor.generation != 1
            || self.certificate.len() > MAX_RECORD
        {
            return Err(Error::Rejected);
        }
        nonzero(&self.predecessor.keyset_id)?;
        sigrelay_crypto::bundle5_provider::check_xwing_public_key(&self.receive_public)
            .map_err(|_| Error::Rejected)?;
        let (share, auth) = rotation::verify(&self.certificate, &self.predecessor, 1, boundary())
            .map_err(|_| Error::Rejected)?;
        if share.device != self.device
            || auth.device != self.device
            || share.generation != 2
            || auth.generation != 2
        {
            return Err(Error::Rejected);
        }
        nonzero(&share.key_id)?;
        nonzero(&auth.keyset_id)?;
        Ok((share, auth))
    }
    pub fn encode(&self) -> Result<Vec<u8>, Error> {
        self.pins()?;
        let mut b = b"SRNETPUB\0\x01".to_vec();
        b.extend(P::TUPLE);
        b.extend(P::ENVIRONMENT_ID);
        b.extend(self.account);
        b.extend(self.device);
        b.extend([
            u8::from(self.enabled),
            u8::from(self.messaging),
            u8::from(self.control),
        ]);
        b.extend(self.generation.to_be_bytes());
        b.extend(self.predecessor.keyset_id);
        b.extend(self.predecessor.public_key);
        b.extend(
            u32::try_from(self.certificate.len())
                .map_err(|_| Error::Rejected)?
                .to_be_bytes(),
        );
        b.extend(&self.certificate);
        b.extend(self.incoming.context);
        b.extend(self.incoming.direction.to_be_bytes());
        b.extend(self.incoming.item);
        b.extend(self.incoming.key_id);
        b.extend(self.incoming.slot.to_be_bytes());
        b.extend(self.receive_public);
        b.extend(self.route);
        b.extend(self.queue);
        if b.len() > MAX_RECORD {
            return Err(Error::Rejected);
        }
        Ok(b)
    }
    pub fn decode(b: &[u8]) -> Result<Self, Error> {
        if b.len() > MAX_RECORD {
            return Err(Error::Rejected);
        }
        let mut r = Reader(b);
        if r.take(10)? != b"SRNETPUB\0\x01"
            || r.take(8)? != P::TUPLE
            || r.take(32)? != P::ENVIRONMENT_ID
        {
            return Err(Error::Rejected);
        }
        let account = r.array()?;
        let device = r.array()?;
        if r.take(3)? != [1, 1, 1] {
            return Err(Error::Rejected);
        }
        let generation = u64::from_be_bytes(r.array()?);
        let predecessor =
            AuthPin::proto_fixture_generation_one(device, r.array()?, r.array()?, boundary())
                .map_err(|_| Error::Rejected)?;
        let size = usize::try_from(u32::from_be_bytes(r.array()?)).map_err(|_| Error::Rejected)?;
        let certificate = r.take(size)?.to_vec();
        let incoming = Descriptor {
            context: r.array()?,
            direction: u16::from_be_bytes(r.array()?),
            item: r.array()?,
            key_id: r.array()?,
            slot: u16::from_be_bytes(r.array()?),
        };
        let record = Self {
            account,
            device,
            enabled: true,
            messaging: true,
            control: true,
            generation,
            predecessor,
            certificate,
            incoming,
            receive_public: r.array()?,
            route: r.array()?,
            queue: r.array()?,
        };
        if !r.0.is_empty() {
            return Err(Error::Rejected);
        }
        record.pins()?;
        Ok(record)
    }
    pub fn read(r: &mut impl Read) -> Result<Self, Error> {
        let mut size = [0; 4];
        r.read_exact(&mut size).map_err(|_| Error::Rejected)?;
        let n = usize::try_from(u32::from_be_bytes(size)).map_err(|_| Error::Rejected)?;
        if n > MAX_RECORD {
            return Err(Error::Rejected);
        }
        let mut b = vec![0; n];
        r.read_exact(&mut b).map_err(|_| Error::Rejected)?;
        Self::decode(&b)
    }
    pub fn write(&self, w: &mut impl Write) -> Result<(), Error> {
        let b = self.encode()?;
        w.write_all(
            &u32::try_from(b.len())
                .map_err(|_| Error::Rejected)?
                .to_be_bytes(),
        )
        .and_then(|()| w.write_all(&b))
        .map_err(|_| Error::Disconnected)
    }
    pub fn principal(&self) -> Principal {
        Principal {
            account: self.account,
            device: self.device,
            generation: self.generation,
            enrollment: [0; 16],
        }
    }
}
struct Reader<'a>(&'a [u8]);
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], Error> {
        let (a, b) = self.0.split_at_checked(n).ok_or(Error::Rejected)?;
        self.0 = b;
        Ok(a)
    }
    fn array<const N: usize>(&mut self) -> Result<[u8; N], Error> {
        self.take(N)?.try_into().map_err(|_| Error::Rejected)
    }
}
/// All-or-nothing frozen pair. P0's incoming descriptor is P1 -> P0.
/// Extra/duplicate records cannot be installed or replaced online.
pub struct Pair {
    records: [Record; 2],
    pins: [(SharePin, AuthPin); 2],
}
impl Pair {
    pub fn new(p0: Record, p1: Record) -> Result<Self, Error> {
        let pins = [p0.pins()?, p1.pins()?];
        if p0.device == p1.device
            || p0.account == p1.account
            || p0.route == p1.route
            || p0.queue == p1.queue
            || p0.route == p0.queue
            || p1.route == p1.queue
            || p0.incoming.direction != 0x8301
            || p1.incoming.direction != 0x8300
            || p0.incoming.context == p1.incoming.context
            || p0.incoming.item == p1.incoming.item
            || p0.incoming.key_id == p1.incoming.key_id
            || p0.receive_public == p1.receive_public
        {
            return Err(Error::Rejected);
        }
        Ok(Self {
            records: [p0, p1],
            pins,
        })
    }
    pub fn records(&self) -> &[Record; 2] {
        &self.records
    }
    pub fn current(&self, device: [u8; 32]) -> Result<(Principal, SharePin, AuthPin), Error> {
        let (r, (share, auth)) = self
            .records
            .iter()
            .zip(&self.pins)
            .find(|(r, _)| r.device == device && r.enabled && r.generation == 2)
            .ok_or(Error::Rejected)?;
        Ok((r.principal(), share.clone(), auth.clone()))
    }
    /// Checks device, flags, account, generation and route against the static pair records.
    pub fn admit(&self, p: Principal, route: [u8; 32]) -> Result<(), Error> {
        let r = self
            .records
            .iter()
            .find(|r| r.device == p.device)
            .ok_or(Error::Rejected)?;
        if !r.enabled
            || !r.messaging
            || p.account != r.account
            || p.generation != r.generation
            || route != r.route
        {
            return Err(Error::Rejected);
        }
        Ok(())
    }
}

/// stdin has no OS read deadline. One bounded producer forwards chunks without
/// logging; the caller's absolute lifetime applies even while setup/control stalls.
/// Dropping the reader disconnects the producer; the owning short-lived binary exits.
pub struct TimedInput {
    input: std::sync::mpsc::Receiver<std::io::Result<Zeroizing<Vec<u8>>>>,
    pending: std::io::Cursor<Zeroizing<Vec<u8>>>,
    deadline: std::time::Instant,
    eof: bool,
    interrupt: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
}
pub const SETUP_WINDOW: std::time::Duration = std::time::Duration::from_secs(1800);
pub const SESSION_WINDOW: std::time::Duration = std::time::Duration::from_secs(1200);
impl TimedInput {
    pub fn session(&mut self) -> Result<(), Error> {
        self.deadline = std::time::Instant::now()
            .checked_add(SESSION_WINDOW)
            .ok_or(Error::Rejected)?;
        Ok(())
    }
    pub fn interrupt_when(&mut self, flag: std::sync::Arc<std::sync::atomic::AtomicBool>) {
        self.interrupt = Some(flag);
    }
    pub fn stdin(lifetime: std::time::Duration) -> Result<Self, Error> {
        let deadline = std::time::Instant::now()
            .checked_add(lifetime)
            .ok_or(Error::Rejected)?;
        let (tx, input) = std::sync::mpsc::sync_channel(1);
        std::thread::spawn(move || {
            let mut stdin = std::io::stdin().lock();
            loop {
                let mut b = Zeroizing::new([0; 1024]);
                match stdin.read(&mut b[..]) {
                    Ok(0) => {
                        let _ = tx.send(Ok(Zeroizing::new(Vec::new())));
                        break;
                    }
                    Ok(n) => {
                        if tx
                            .send(Ok(Zeroizing::new(b.get(..n).unwrap_or_default().to_vec())))
                            .is_err()
                        {
                            break;
                        }
                    }
                    Err(_) => {
                        let _ = tx.send(Err(std::io::ErrorKind::Other.into()));
                        break;
                    }
                }
            }
        });
        Ok(Self {
            input,
            pending: std::io::Cursor::new(Zeroizing::new(Vec::new())),
            deadline,
            eof: false,
            interrupt: None,
        })
    }
}
impl Read for TimedInput {
    fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
        if b.is_empty() || self.eof {
            return Ok(0);
        }
        loop {
            if self
                .interrupt
                .as_ref()
                .is_some_and(|f| f.load(std::sync::atomic::Ordering::SeqCst))
            {
                return Err(std::io::ErrorKind::ConnectionAborted.into());
            }
            let timeout = self
                .deadline
                .checked_duration_since(std::time::Instant::now())
                .ok_or_else(|| std::io::Error::from(std::io::ErrorKind::TimedOut))?;
            let n = self.pending.read(b)?;
            if n != 0 {
                return Ok(n);
            }
            match self
                .input
                .recv_timeout(timeout.min(std::time::Duration::from_millis(50)))
            {
                Ok(Ok(bytes)) => {
                    self.eof = bytes.is_empty();
                    self.pending = std::io::Cursor::new(bytes);
                    return self.pending.read(b);
                }
                Ok(Err(e)) => return Err(e),
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                    return Err(std::io::ErrorKind::UnexpectedEof.into());
                }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => (),
            }
        }
    }
}

#[cfg(test)]
mod tests;
