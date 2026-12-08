//! Host-net's raw TCP client and listener capabilities.

use std::io::{self, ErrorKind};
use std::net::{IpAddr, SocketAddr, TcpListener, TcpStream, ToSocketAddrs};
use std::sync::{Arc, Mutex, RwLock, Weak};
use std::time::{Duration, Instant};

use flight_entity::{FlightError, FlightErrorKind};
use flight_signals::{Signal, clear_signal, create_signal, emit_signal, retain_signal};
use flight_socket::contract::create_tcp_socket_accepted;
use flight_socket::{
    HostSocketListenerCapability, HostSocketTcpCapability, TcpSocketAccepted, TcpSocketConnection,
    TcpSocketConnectionFuture, TcpSocketListener, TcpSocketOptions,
};
use futures_channel::oneshot;

use crate::{NetHost, net_tcp_stream::create_net_tcp_connection, net_transport::NetTransport};

const TCP_CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const TCP_ACCEPT_INTERVAL: Duration = Duration::from_millis(20);

struct TcpListenerOwner {
    listener: Mutex<Option<TcpListener>>,
    accepted: Signal<TcpSocketAccepted>,
    closed: Signal<()>,
}

/// Supplies a native listener that observes the host's shutdown.
// flight-lint: allow(conform-extra) host-web cannot bind a TCP listener
pub fn create_net_host_socket_listener_capability(host: &NetHost) -> HostSocketListenerCapability {
    let transport = host.transport.clone();
    return HostSocketListenerCapability {
        provider: host.provider.clone(),
        listen: Arc::new(move |options| bind_listener(&transport, options)),
    };
}

/// Supplies native TCP client streams that observe the host's shutdown.
// flight-lint: allow(conform-extra) host-web cannot open native TCP connections
pub fn create_net_host_socket_tcp_capability(host: &NetHost) -> HostSocketTcpCapability {
    let transport = host.transport.clone();
    return HostSocketTcpCapability {
        provider: host.provider.clone(),
        connect: Arc::new(move |options| {
            create_tcp_connection_job(transport.clone(), options, |transport, stream| {
                let control = stream.try_clone()?;
                create_net_tcp_connection(transport, control, stream)
            })
        }),
    };
}

pub(crate) fn create_tcp_connection_job(
    transport: Arc<RwLock<Option<NetTransport>>>,
    options: TcpSocketOptions,
    finish: impl FnOnce(Arc<RwLock<Option<NetTransport>>>, TcpStream) -> io::Result<TcpSocketConnection>
    + Send
    + 'static,
) -> TcpSocketConnectionFuture {
    return Box::pin(async move {
        if transport.read().unwrap().is_none() {
            return Err(tcp_error("net host is closed"));
        }
        let (send, receive) = oneshot::channel();
        std::thread::Builder::new()
            .name("flight-tcp-connect".into())
            .spawn(move || {
                let result = dial_tcp(&options).and_then(|stream| {
                    if transport.read().unwrap().is_none() {
                        return Err(io::Error::new(
                            ErrorKind::NotConnected,
                            "net host is closed",
                        ));
                    }
                    return finish(transport, stream);
                });
                let _ = send.send(result);
            })
            .map_err(|error| tcp_error(&error.to_string()))?;
        return receive
            .await
            .map_err(|_| tcp_error("TCP connection was interrupted"))?
            .map_err(|error| tcp_error(&error.to_string()));
    });
}

fn bind_listener(
    transport: &Arc<RwLock<Option<NetTransport>>>,
    options: &TcpSocketOptions,
) -> Option<TcpSocketListener> {
    if transport.read().unwrap().is_none() {
        return None;
    }
    let local = SocketAddr::new(
        options.host.parse::<IpAddr>().ok()?,
        u16::try_from(options.port).ok()?,
    );
    let listener = TcpListener::bind(local).ok()?;
    listener.set_nonblocking(true).ok()?;
    let local = listener.local_addr().ok()?;
    let owner = Arc::new(TcpListenerOwner {
        listener: Mutex::new(Some(listener)),
        accepted: create_signal(),
        closed: create_signal(),
    });
    let worker_owner = Arc::downgrade(&owner);
    let worker_transport = transport.clone();
    std::thread::Builder::new()
        .name("flight-tcp-listener".into())
        .spawn(move || drive_listener(&worker_owner, &worker_transport))
        .ok()?;
    return Some(TcpSocketListener {
        local_host: local.ip().to_string(),
        local_port: local.port(),
        on_tcp_socket_accepted: retain_signal(&owner.accepted),
        on_tcp_socket_listener_close: retain_signal(&owner.closed),
        close: Arc::new(move || close_listener(&owner)),
    });
}

fn close_listener(owner: &TcpListenerOwner) {
    let listener = owner.listener.lock().unwrap().take();
    if listener.is_some() {
        drop(listener);
        clear_signal(&owner.accepted);
        emit_signal(&owner.closed, &());
        clear_signal(&owner.closed);
    }
}

fn dial_tcp(options: &TcpSocketOptions) -> io::Result<TcpStream> {
    let port = u16::try_from(options.port)
        .map_err(|error| io::Error::new(ErrorKind::InvalidInput, error))?;
    let addresses = (options.host.as_str(), port).to_socket_addrs()?;
    // flight-lint: allow(hidden-state) bound the total connect time across all resolved addresses
    let started = Instant::now();
    let mut last_error = io::Error::new(
        ErrorKind::AddrNotAvailable,
        "the host yielded no TCP address",
    );
    for address in addresses {
        let Some(remaining) = TCP_CONNECT_TIMEOUT.checked_sub(started.elapsed()) else {
            return Err(io::Error::new(ErrorKind::TimedOut, "TCP connect timed out"));
        };
        if remaining.is_zero() {
            return Err(io::Error::new(ErrorKind::TimedOut, "TCP connect timed out"));
        }
        match TcpStream::connect_timeout(&address, remaining) {
            Ok(stream) => return Ok(stream),
            Err(error) => last_error = error,
        }
    }
    return Err(last_error);
}

fn drive_listener(owner: &Weak<TcpListenerOwner>, transport: &Arc<RwLock<Option<NetTransport>>>) {
    while let Some(active) = owner.upgrade() {
        if transport.read().unwrap().is_none() {
            close_listener(&active);
            return;
        }
        let accepted = {
            let guard = active.listener.lock().unwrap();
            let Some(listener) = guard.as_ref() else {
                return;
            };
            listener.accept()
        };
        match accepted {
            Ok((stream, address)) => {
                if stream.set_nonblocking(false).is_ok()
                    && let Ok(control) = stream.try_clone()
                    && let Ok(connection) =
                        create_net_tcp_connection(transport.clone(), control, stream)
                {
                    let accepted = create_tcp_socket_accepted(
                        address.ip().to_string(),
                        address.port(),
                        connection,
                    );
                    emit_signal(&active.accepted, &accepted);
                }
            }
            Err(error) if error.kind() == ErrorKind::WouldBlock => {
                drop(active);
                std::thread::park_timeout(TCP_ACCEPT_INTERVAL);
            }
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(_) => {
                close_listener(&active);
                return;
            }
        }
    }
}

fn tcp_error(message: &str) -> FlightError {
    return FlightError {
        kind: FlightErrorKind::NotReadableError,
        message: message.into(),
    };
}
