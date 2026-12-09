use std::io::{ErrorKind, Read, Write};
use std::net::TcpListener;
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use rustls::{ServerConfig, ServerConnection, StreamOwned};

// Generated for these tests with local OpenSSL. The CA is not a production trust root and the
// checked-in key belongs to the disposable localhost test server.
pub const TLS_ROOT: &[u8] = include_bytes!("fixtures/tls/ca.der");
const SERVER_CERT: &[u8] = include_bytes!("fixtures/tls/server.der");
const SERVER_KEY: &[u8] = include_bytes!("fixtures/tls/server-key.der");
pub const ECHO_SIZE: usize = 6;

pub struct TlsEcho {
    pub port: u16,
    pub worker: JoinHandle<usize>,
}

pub fn start_tls_echo(attempts: usize) -> TlsEcho {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    listener.set_nonblocking(true).unwrap();
    let port = listener.local_addr().unwrap().port();
    let key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(SERVER_KEY.to_vec()));
    #[expect(
        deprecated,
        reason = "The loopback server uses the explicit ring provider selected by the HTTPS feature"
    )]
    let provider = rustls::crypto::ring::default_provider();
    let config = ServerConfig::builder_with_provider(Arc::new(provider))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(vec![CertificateDer::from(SERVER_CERT.to_vec())], key)
        .unwrap();
    let config = Arc::new(config);
    let worker = thread::spawn(move || {
        let mut successful = 0;
        let deadline = Instant::now() + Duration::from_secs(15);
        for _ in 0..attempts {
            let socket = loop {
                match listener.accept() {
                    Ok((socket, _)) => break socket,
                    Err(error)
                        if error.kind() == ErrorKind::WouldBlock && Instant::now() < deadline =>
                    {
                        thread::park_timeout(Duration::from_millis(10));
                    }
                    Err(error) => panic!("TLS loopback accept: {error}"),
                }
            };
            socket.set_nonblocking(false).unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(3)))
                .unwrap();
            socket
                .set_write_timeout(Some(Duration::from_secs(3)))
                .unwrap();
            let mut stream =
                StreamOwned::new(ServerConnection::new(config.clone()).unwrap(), socket);
            let mut bytes = [0; ECHO_SIZE];
            if stream.read_exact(&mut bytes).is_ok() {
                stream.write_all(&bytes).unwrap();
                stream.flush().unwrap();
                stream.conn.send_close_notify();
                stream.flush().unwrap();
                successful += 1;
            }
        }
        successful
    });
    return TlsEcho { port, worker };
}
