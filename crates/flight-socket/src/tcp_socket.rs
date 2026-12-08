//! flight-compiler: target-native

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};

use flight_entity::{FlightError, FlightErrorKind};
use flight_host::ProviderRef;
use flight_signals::Signal;

use crate::{TcpSocketConnection, TcpSocketOptions};

pub type TcpSocketConnectionFuture =
    Pin<Box<dyn Future<Output = Result<TcpSocketConnection, FlightError>> + Send>>;

#[derive(Clone)]
pub struct HostSocketTcpCapability {
    pub provider: ProviderRef,
    pub connect: Arc<dyn Fn(TcpSocketOptions) -> TcpSocketConnectionFuture + Send + Sync>,
}

#[derive(Clone)]
pub struct HostSocketListenerCapability {
    pub provider: ProviderRef,
    pub listen: Arc<dyn Fn(&TcpSocketOptions) -> Option<TcpSocketListener> + Send + Sync>,
}

/// A single accepted connection. Signal listeners may take it once.
#[derive(Clone)]
pub struct TcpSocketAccepted {
    pub host: String,
    pub port: u16,
    connection: Arc<Mutex<Option<TcpSocketConnection>>>,
}

/// The backend-owned listener and its signals. Closing it releases the address. Connections
/// already taken by callers have their own lifetime.
#[derive(Clone)]
pub struct TcpSocketListener {
    pub local_host: String,
    pub local_port: u16,
    pub on_tcp_socket_accepted: Signal<TcpSocketAccepted>,
    pub on_tcp_socket_listener_close: Signal<()>,
    pub close: Arc<dyn Fn() + Send + Sync>,
}

/// Wraps a new connection in the one-take value the host emits to listener subscribers.
pub fn create_tcp_socket_accepted(
    host: String,
    port: u16,
    connection: TcpSocketConnection,
) -> TcpSocketAccepted {
    return TcpSocketAccepted {
        host,
        port,
        connection: Arc::new(Mutex::new(Some(connection))),
    };
}

pub fn create_tcp_socket_options(host: &str, port: i32) -> TcpSocketOptions {
    return TcpSocketOptions {
        host: host.to_string(),
        port,
    };
}

pub fn close_tcp_socket_listener(listener: &TcpSocketListener) {
    (listener.close)();
}

/// The host resolves a hostname and opens an independent byte connection.
pub async fn connect_tcp_socket(
    host_socket_tcp: Option<&HostSocketTcpCapability>,
    options: &TcpSocketOptions,
) -> Result<TcpSocketConnection, FlightError> {
    let Some(host) = host_socket_tcp else {
        return Err(FlightError {
            kind: FlightErrorKind::NotSupportedError,
            message: "host.socket.tcp is absent".into(),
        });
    };
    if options.host.is_empty() || !(1..=65535).contains(&options.port) {
        return Err(FlightError {
            kind: FlightErrorKind::SyntaxError,
            message: "expected a host and a TCP port from 1 through 65535".into(),
        });
    }
    return (host.connect)(options.clone()).await;
}

pub fn get_tcp_socket_accepted_host(accepted: &TcpSocketAccepted) -> &str {
    return &accepted.host;
}

pub fn get_tcp_socket_accepted_port(accepted: &TcpSocketAccepted) -> u16 {
    return accepted.port;
}

pub fn get_tcp_socket_listener_local_host(listener: &TcpSocketListener) -> &str {
    return &listener.local_host;
}

pub fn get_tcp_socket_listener_local_port(listener: &TcpSocketListener) -> u16 {
    return listener.local_port;
}

/// Listens on a numeric local IP address. Port zero requests an ephemeral port.
pub fn listen_tcp_socket(
    host_socket_listener: Option<&HostSocketListenerCapability>,
    options: &TcpSocketOptions,
) -> Option<TcpSocketListener> {
    u16::try_from(options.port).ok()?;
    return (host_socket_listener?.listen)(options);
}

pub fn take_tcp_socket_connection(accepted: &TcpSocketAccepted) -> Option<TcpSocketConnection> {
    return accepted.connection.lock().unwrap().take();
}
