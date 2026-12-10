use super::*;

fn handshake(
    client: &mut ClientConnection,
    server: &mut ServerConnection,
) -> Result<(), rustls::Error> {
    for _ in 0..10 {
        let mut bytes = Vec::new();
        client.write_tls(&mut bytes).unwrap();
        server.read_tls(&mut std::io::Cursor::new(bytes)).unwrap();
        server.process_new_packets()?;
        let mut bytes = Vec::new();
        server.write_tls(&mut bytes).unwrap();
        client.read_tls(&mut std::io::Cursor::new(bytes)).unwrap();
        client.process_new_packets()?;
        if !client.is_handshaking() && !server.is_handshaking() {
            return Ok(());
        }
    }
    panic!("handshake did not finish")
}

#[test]
fn tls12_peer_works_but_edge_rejects_it() {
    let (server12, client12, _) = make_configs(&[&rustls::version::TLS12]);
    let name = ServerName::try_from("localhost").unwrap();
    let mut client = ClientConnection::new(client12.clone(), name.clone()).unwrap();
    let mut server = ServerConnection::new(server12).unwrap();
    handshake(&mut client, &mut server).unwrap();
    assert!(client.protocol_version() == Some(rustls::ProtocolVersion::TLSv1_2));

    // Use the actual production edge configuration, not a test TLS version list.
    let (config, _, cert) = configs();
    let mut roots = RootCertStore::empty();
    roots.add(cert).unwrap();
    let client12 =
        ClientConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
            .with_protocol_versions(&[&rustls::version::TLS12])
            .unwrap()
            .with_root_certificates(roots)
            .with_no_client_auth();
    let mut client = ClientConnection::new(Arc::new(client12), name).unwrap();
    let mut server = ServerConnection::new(config).unwrap();
    assert!(matches!(
        handshake(&mut client, &mut server),
        Err(rustls::Error::PeerIncompatible(_))
    ));
}

#[test]
fn native_transport_rejects_tls12_only_server() {
    use sigrelay_native::transport::Transport;
    let (server12, _, cert) = make_configs(&[&rustls::version::TLS12]);
    let listener = std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).unwrap();
    let address = listener.local_addr().unwrap();
    let server = std::thread::spawn(move || {
        let (mut socket, _) = listener.accept().unwrap();
        socket
            .set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();
        socket
            .set_write_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();
        let mut connection = ServerConnection::new(server12).unwrap();
        assert!(connection.complete_io(&mut socket).is_err());
        assert!(connection.protocol_version().is_none());
    });
    assert!(matches!(
        Transport::new(address, ServerName::try_from("localhost").unwrap(), cert),
        Err(Error::Rejected)
    ));
    server.join().unwrap();
}

/// D4-opus-07 (INV-7: every reconnect needs LOGIN): the production configuration issues no TLS 1.3
/// ticket and accepts no early data, so a client with a ticket store and early data enabled makes a
/// full handshake on every connection.
#[test]
fn production_tls_issues_no_ticket_and_never_resumes() {
    let (config, client, _) = configs();
    let mut early = (*client).clone();
    early.enable_early_data = true;
    let early = Arc::new(early);
    for connection in 0..2 {
        let name = ServerName::try_from("localhost").unwrap();
        let mut c = ClientConnection::new(early.clone(), name).unwrap();
        let mut s = ServerConnection::new(config.clone()).unwrap();
        handshake(&mut c, &mut s).unwrap();
        // Carry the post-handshake flight, where a NewSessionTicket would travel.
        for _ in 0..2 {
            let mut bytes = Vec::new();
            s.write_tls(&mut bytes).unwrap();
            c.read_tls(&mut std::io::Cursor::new(bytes)).unwrap();
            c.process_new_packets().unwrap();
        }
        assert_eq!(
            c.handshake_kind(),
            Some(rustls::HandshakeKind::Full),
            "connection {connection}"
        );
        assert_eq!(c.tls13_tickets_received(), 0, "connection {connection}");
        assert!(!c.is_early_data_accepted());
    }
}
