//! Authenticated native TLS connections over the same Flight stream adapter as raw TCP.

use flight_socket::HostSocketTlsCapability;

use crate::NetHost;

/// Supplies TLS if the native host was built with TLS support. The web socket group omits it.
// flight-lint: allow(conform-extra) host-web does not supply raw TLS connections
pub fn create_net_host_socket_tls_capability(host: &NetHost) -> Option<HostSocketTlsCapability> {
    #[cfg(feature = "https")]
    {
        return Some(backend::create_tls_capability(host));
    }
    #[cfg(not(feature = "https"))]
    {
        let _ = host;
        return None;
    }
}

#[cfg(feature = "https")]
mod backend {
    use std::io::{self, ErrorKind, Read, Write};
    use std::net::{Shutdown, TcpStream};
    use std::sync::{Arc, RwLock};
    use std::time::{Duration, Instant};

    use flight_buffer::get_array_buffer_storage;
    use flight_socket::{
        HostSocketTlsCapability, TcpSocketConnection, TcpSocketOptions, TlsSocketOptions,
    };
    use rustls::pki_types::{CertificateDer, ServerName};
    use rustls::{ClientConfig, ClientConnection, RootCertStore, StreamOwned};

    use crate::NetHost;
    use crate::net_tcp_socket::create_tcp_connection_job;
    use crate::net_tcp_stream::{NetTcpWire, create_net_tcp_connection};
    use crate::net_transport::NetTransport;

    const TLS_HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(5);

    struct HandshakeWire<'a> {
        socket: &'a mut TcpStream,
        transport: &'a RwLock<Option<NetTransport>>,
        started: Instant,
    }

    pub(super) fn create_tls_capability(host: &NetHost) -> HostSocketTlsCapability {
        let transport = host.transport.clone();
        return HostSocketTlsCapability {
            provider: host.provider.clone(),
            connect: Arc::new(move |options| {
                let endpoint = TcpSocketOptions {
                    host: options.host.clone(),
                    port: options.port,
                };
                create_tcp_connection_job(transport.clone(), endpoint, move |transport, stream| {
                    complete_tls_handshake(transport, stream, options)
                })
            }),
        };
    }

    fn complete_tls_handshake(
        transport: Arc<RwLock<Option<NetTransport>>>,
        mut socket: TcpStream,
        options: TlsSocketOptions,
    ) -> io::Result<TcpSocketConnection> {
        let mut roots = RootCertStore::empty();
        roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
        if let Some(view) = options.root_certificate {
            let storage = get_array_buffer_storage(&view.buffer);
            let bytes = storage.read().unwrap();
            let der = view
                .byte_offset
                .checked_add(view.byte_length)
                .and_then(|end| bytes.get(view.byte_offset..end))
                .ok_or_else(|| {
                    io::Error::new(ErrorKind::InvalidInput, "invalid trust anchor view")
                })?;
            roots
                .add(CertificateDer::from(der.to_vec()))
                .map_err(|error| io::Error::new(ErrorKind::InvalidInput, error))?;
        }
        let server_name = ServerName::try_from(options.server_name)
            .map_err(|error| io::Error::new(ErrorKind::InvalidInput, error))?;
        let config =
            ClientConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
                .with_safe_default_protocol_versions()
                .map_err(io::Error::other)?
                .with_root_certificates(roots)
                .with_no_client_auth();
        let mut tls =
            ClientConnection::new(Arc::new(config), server_name).map_err(io::Error::other)?;
        // flight-lint: allow(hidden-state) an absolute TLS handshake deadline bounds peer stalls
        {
            let mut wire = HandshakeWire {
                socket: &mut socket,
                started: Instant::now(),
                transport: &transport,
            };
            while tls.is_handshaking() {
                tls.complete_io(&mut wire)?;
            }
        }
        let control = socket.try_clone()?;
        return create_net_tcp_connection(transport, control, StreamOwned::new(tls, socket));
    }

    impl HandshakeWire<'_> {
        fn timeout(&self) -> io::Result<Duration> {
            if self.transport.read().unwrap().is_none() {
                return Err(io::Error::new(
                    ErrorKind::NotConnected,
                    "net host is closed",
                ));
            }
            return TLS_HANDSHAKE_TIMEOUT
                .checked_sub(self.started.elapsed())
                .filter(|timeout| !timeout.is_zero())
                .ok_or_else(|| io::Error::new(ErrorKind::TimedOut, "TLS handshake timed out"));
        }
    }

    impl Read for HandshakeWire<'_> {
        fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
            self.socket.set_read_timeout(Some(self.timeout()?))?;
            return self.socket.read(out);
        }
    }

    impl Write for HandshakeWire<'_> {
        fn write(&mut self, data: &[u8]) -> io::Result<usize> {
            self.socket.set_write_timeout(Some(self.timeout()?))?;
            return self.socket.write(data);
        }

        fn flush(&mut self) -> io::Result<()> {
            return self.socket.flush();
        }
    }

    impl NetTcpWire for StreamOwned<ClientConnection, TcpStream> {
        fn close_write(&mut self) -> io::Result<()> {
            self.conn.send_close_notify();
            self.flush()?;
            return self.sock.shutdown(Shutdown::Write);
        }
    }
}
