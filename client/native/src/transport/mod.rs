//! HTTPS native RelayPort. One live connection; streamed pages use chunked HTTP.
//! Disconnect/cancel clears authority; callers explicitly LOGIN after reconnect.
use rustls::{
    pki_types::{CertificateDer, ServerName},
    ClientConfig, ClientConnection, RootCertStore, StreamOwned,
};
use sigrelay_relay_interface::{http, *};
use std::{io::Read, net::SocketAddr, sync::Arc, time::Duration};
use zeroize::Zeroizing;
/// How long one `next_page` waits for a push to start before it returns `None`.
/// A local poll bound only: no request or traffic is sent (V2-RELAY-003).
const IDLE_POLL: Duration = Duration::from_millis(100);
#[cfg(all(target_os = "android", feature = "proto-network-app"))]
#[allow(unsafe_code)] // Reviewed socket/connect/poll/peer-credential OS seam.
mod android;
mod connected;
pub mod endpoint;
use endpoint::SessionEndpoint;
pub struct Transport {
    endpoint: SessionEndpoint,
    name: ServerName<'static>,
    config: Arc<ClientConfig>,
    io: Option<StreamOwned<ClientConnection, connected::Connected>>,
    stream: Option<(StreamId, Vec<u8>)>,
    serial: u64,
}
impl Transport {
    /// CA is supplied by the owning binary's compiled trust configuration. There
    /// is no OS trust-store fallback or insecure verifier. PROTO uses its test CA
    /// only under the PROTO feature in that binary; no CA is installed globally.
    pub fn new(
        address: SocketAddr,
        name: ServerName<'static>,
        ca: CertificateDer<'static>,
    ) -> Result<Self, Error> {
        let mut out = Self::deferred(address, name, ca)?;
        out.reconnect()?;
        Ok(out)
    }
    /// Configure trust without opening a socket. Only explicit connection actions connect.
    pub fn deferred(
        address: SocketAddr,
        name: ServerName<'static>,
        ca: CertificateDer<'static>,
    ) -> Result<Self, Error> {
        Self::deferred_endpoint(SessionEndpoint::tcp(address)?, name, ca)
    }
    pub fn deferred_endpoint(
        endpoint: SessionEndpoint,
        name: ServerName<'static>,
        ca: CertificateDer<'static>,
    ) -> Result<Self, Error> {
        let mut roots = RootCertStore::empty();
        roots.add(ca).map_err(|_| Error::Rejected)?;
        let config =
            ClientConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
                .with_protocol_versions(&[&rustls::version::TLS13])
                .map_err(|_| Error::Rejected)?
                .with_root_certificates(roots)
                .with_no_client_auth();
        Ok(Self {
            endpoint,
            name,
            config: Arc::new(config),
            io: None,
            stream: None,
            serial: 0,
        })
    }
    pub fn is_connected(&self) -> bool {
        self.io.is_some()
    }
    pub fn exporter(&self) -> Result<Zeroizing<[u8; 32]>, Error> {
        let conn = &self.io.as_ref().ok_or(Error::Disconnected)?.conn;
        if conn.is_handshaking() {
            return Err(Error::Rejected);
        }
        conn.export_keying_material(
            Zeroizing::new([0; 32]),
            b"EXPORTER-Channel-Binding",
            Some(&[]),
        )
        .map_err(|_| Error::Rejected)
    }
    fn subscribe_inner(&mut self, r: &Request<'_>) -> Result<StreamId, Error> {
        let io = self.io.as_mut().ok_or(Error::Disconnected)?;
        http::write_message(io, "POST /stream HTTP/1.1", r.as_bytes())?;
        // Strict response binding: a streaming server sends this exact preamble.
        for expected in [
            "HTTP/1.1 200 OK\r\n",
            "Transfer-Encoding: chunked\r\n",
            "Content-Type: application/srbe\r\n",
            "\r\n",
        ] {
            if http::line(io)? != expected {
                return Err(Error::Rejected);
            }
        }
        self.serial = self.serial.checked_add(1).ok_or(Error::Rejected)?;
        let id = StreamId(self.serial);
        self.stream = Some((id, r.as_bytes().to_vec()));
        Ok(id)
    }
    fn exchange_inner(&mut self, r: &Request<'_>) -> Result<Response, Error> {
        if self.stream.is_some() {
            return Err(Error::Backpressure);
        }
        let io = self.io.as_mut().ok_or(Error::Disconnected)?;
        http::write_message(io, "POST /srbe HTTP/1.1", r.as_bytes())?;
        let n = http::headers(io, "HTTP/1.1 200 OK\r\n")?;
        Response::decode(r, http::read_body(io, n)?)
    }
}
impl RelayPort for Transport {
    fn exchange(&mut self, r: Request<'_>) -> Result<Response, Error> {
        let result = self.exchange_inner(&r);
        if result.is_err() && result.as_ref().err() != Some(&Error::Backpressure) {
            self.disconnect();
        }
        result
    }
    fn subscribe(&mut self, r: Request<'_>) -> Result<StreamId, Error> {
        if r.operation != Operation::Subscribe {
            return Err(Error::Rejected);
        }
        if self.stream.is_some() {
            return Err(Error::Backpressure);
        }
        let result = self.subscribe_inner(&r);
        if result.is_err() {
            self.disconnect();
        }
        result
    }

    fn next_page(&mut self, id: StreamId) -> Result<Option<Response>, Error> {
        let (active, request) = self.stream.as_ref().ok_or(Error::Rejected)?;
        if *active != id {
            return Err(Error::Rejected);
        }
        let request = request.clone();
        let r = Request::decode(MESSAGES, &request)?;
        let io = self.io.as_mut().ok_or(Error::Disconnected)?;
        let result = (|| {
            // No push is pending on an idle subscription (V2-RELAY-039): wait a bounded
            // time for the next chunk to start; a started chunk is then read whole.
            if !push_started(io, IDLE_POLL)? {
                return Ok(None);
            }
            let size =
                usize::from_str_radix(http::line(io)?.trim(), 16).map_err(|_| Error::Rejected)?;
            if size == 0 {
                if http::line(io)? != "\r\n" {
                    return Err(Error::Rejected);
                }
                return Err(Error::StreamEnded);
            }
            let bytes = http::read_body(io, size)?;
            let mut end = [0; 2];
            io.read_exact(&mut end).map_err(|_| Error::Disconnected)?;
            if end != *b"\r\n" {
                return Err(Error::Rejected);
            }
            let response = Response::decode(&r, bytes)?;
            // V2-RELAY-039: a push always carries at least one entry. An OK push with
            // only its PageHeader cannot be intaken (V2-RECV-042), so the subscription
            // ends (V2-RECV-044) and the caller resumes from its committed cursor.
            if response.as_bytes().get(88..90) == Some(&0x9200u16.to_be_bytes())
                && response.as_bytes().get(90..92) == Some(&1u16.to_be_bytes())
            {
                return Err(Error::Rejected);
            }
            Ok(Some(response))
        })();
        if result.is_err() {
            self.disconnect();
        }
        result
    }
    fn cancel(&mut self, id: StreamId) {
        if self.stream.as_ref().is_some_and(|s| s.0 == id) {
            self.disconnect();
        }
    }
    fn disconnect(&mut self) {
        if let Some(mut io) = self.io.take() {
            io.conn.send_close_notify();
            let _ = io.sock.shutdown(std::net::Shutdown::Both);
        }
        self.stream = None;
    }
    fn reconnect(&mut self) -> Result<(), Error> {
        self.disconnect();
        let socket = self.endpoint.connect()?;
        self.attach(socket)
    }
}
/// Whether plaintext of the next chunk is available within `wait`. rustls keeps any
/// partial TLS record it has read, so returning `false` loses no stream state.
fn push_started(
    io: &mut StreamOwned<ClientConnection, connected::Connected>,
    wait: Duration,
) -> Result<bool, Error> {
    let deadline = std::time::Instant::now()
        .checked_add(wait)
        .ok_or(Error::Rejected)?;
    loop {
        let state = io
            .conn
            .process_new_packets()
            .map_err(|_| Error::Disconnected)?;
        if state.plaintext_bytes_to_read() > 0 {
            return Ok(true);
        }
        if state.peer_has_closed() {
            return Err(Error::Disconnected);
        }
        let Some(remaining) = deadline
            .checked_duration_since(std::time::Instant::now())
            .filter(|d| !d.is_zero())
        else {
            return Ok(false);
        };
        io.sock
            .read_timeout(remaining)
            .map_err(|_| Error::Disconnected)?;
        let read = io.conn.read_tls(&mut io.sock);
        io.sock
            .read_timeout(connected::READ)
            .map_err(|_| Error::Disconnected)?;
        match read {
            Ok(0) => return Err(Error::Disconnected),
            Ok(_) => {}
            Err(e)
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) => {}
            Err(_) => return Err(Error::Disconnected),
        }
    }
}
impl Transport {
    fn attach(&mut self, socket: connected::Connected) -> Result<(), Error> {
        socket.deadlines().map_err(|_| Error::Disconnected)?;
        let conn = ClientConnection::new(self.config.clone(), self.name.clone())
            .map_err(|_| Error::Rejected)?;
        let mut io = StreamOwned::new(conn, socket);
        while io.conn.is_handshaking() {
            io.conn
                .complete_io(&mut io.sock)
                .map_err(|_| Error::Rejected)?;
        }
        self.io = Some(io);
        Ok(())
    }
}

#[cfg(all(test, feature = "proto-network-app"))]
mod network_app_tls;
