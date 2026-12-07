//! flight-compiler: target-native

//! Socket capability seam: framed connection lifecycle, opt-in event signals and raw TCP byte
//! streams, all routed through explicit host providers. No WebSocket, TCP or browser transport
//! lives here; every connection, event sink and stream comes from the caller's host.

mod enable_socket_guards;
mod explain_socket_send_failure;
mod host_explain;
mod socket;
mod socket_resolution;
mod socket_sugar;
mod tcp_socket;
mod tls_socket;
mod types;
mod udp_socket;

pub mod contract;

// Public lane: the functions exported by pinned TS `index.ts`, plus the locally owned types their
// signatures use. `initialize_socket` and `set_socket_guard` stay contract-only.
pub use contract::are_socket_guards_enabled;
pub use contract::attach_socket;
pub use contract::bind_udp_socket;
pub use contract::close_socket;
pub use contract::close_tcp_socket_connection;
pub use contract::close_tcp_socket_listener;
pub use contract::close_udp_socket;
pub use contract::connect_tcp_socket;
pub use contract::connect_tls_socket;
pub use contract::create_socket;
pub use contract::create_socket_guard_state;
pub use contract::create_tcp_socket_options;
pub use contract::create_tls_socket_options;
pub use contract::create_udp_socket_options;
pub use contract::detach_socket;
pub use contract::disable_socket_guards;
pub use contract::dispose_socket;
pub use contract::enable_socket_guards;
pub use contract::enable_socket_signals;
pub use contract::explain_socket_send_failure;
pub use contract::get_socket_ready_state;
pub use contract::get_tcp_socket_accepted_host;
pub use contract::get_tcp_socket_accepted_port;
pub use contract::get_tcp_socket_listener_local_host;
pub use contract::get_tcp_socket_listener_local_port;
pub use contract::get_udp_datagram_data;
pub use contract::get_udp_datagram_host;
pub use contract::get_udp_datagram_port;
pub use contract::get_udp_socket_local_host;
pub use contract::get_udp_socket_local_port;
pub use contract::listen_tcp_socket;
pub use contract::open_tcp_socket;
pub use contract::resolve_socket_hostname;
pub use contract::send_socket_message;
pub use contract::send_udp_datagram;
pub use contract::take_tcp_socket_connection;

pub use contract::HostSocketCapabilities;
pub use contract::HostSocketCapability;
pub use contract::HostSocketDatagramCapability;
pub use contract::HostSocketListenerCapability;
pub use contract::HostSocketResolutionCapability;
pub use contract::HostSocketTcpCapability;
pub use contract::HostSocketTlsCapability;
pub use contract::Socket;
pub use contract::SocketBinaryType;
pub use contract::SocketCloseInfo;
pub use contract::SocketConnection;
pub use contract::SocketEventSink;
pub use contract::SocketGuard;
pub use contract::SocketGuardNotice;
pub use contract::SocketGuardOperation;
pub use contract::SocketGuardReason;
pub use contract::SocketGuardState;
pub use contract::SocketGuardStateMethods;
pub use contract::SocketGuardStateRef;
pub use contract::SocketHostnameResolutionFuture;
pub use contract::SocketMessage;
pub use contract::SocketMessageData;
pub use contract::SocketMethods;
pub use contract::SocketOptions;
pub use contract::SocketReadyState;
pub use contract::SocketRuntime;
pub use contract::SocketSendFailureExplanation;
pub use contract::SocketSendFailureReason;
pub use contract::SocketSignals;
pub use contract::TcpSocketAccepted;
pub use contract::TcpSocketConnection;
pub use contract::TcpSocketConnectionFuture;
pub use contract::TcpSocketListener;
pub use contract::TcpSocketOptions;
pub use contract::TlsSocketOptions;
pub use contract::UdpDatagram;
pub use contract::UdpSocket;
pub use contract::UdpSocketOptions;
