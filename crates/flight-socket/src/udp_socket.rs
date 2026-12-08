//! flight-compiler: target-native

use std::sync::Arc;

use flight_buffer::ArrayBufferView;
use flight_host::ProviderRef;
use flight_signals::Signal;

/// The local IP address and port to bind. Port zero requests an ephemeral port.
#[derive(Clone, Default)]
pub struct UdpSocketOptions {
    pub host: String,
    pub port: u16,
}

/// One datagram, including its source address. An empty buffer is a valid datagram.
#[derive(Clone)]
pub struct UdpDatagram {
    pub data: ArrayBufferView,
    pub host: String,
    pub port: u16,
}

/// Backend-owned datagram connection. A socket emits close once and refuses later sends.
#[derive(Clone)]
pub struct UdpSocket {
    pub local_host: String,
    pub local_port: u16,
    pub on_udp_datagram: Signal<UdpDatagram>,
    pub on_udp_socket_close: Signal<()>,
    pub send: Arc<dyn Fn(&str, u16, &ArrayBufferView) -> bool + Send + Sync>,
    pub close: Arc<dyn Fn() + Send + Sync>,
}

#[derive(Clone)]
pub struct HostSocketDatagramCapability {
    pub provider: ProviderRef,
    pub bind: Arc<dyn Fn(&UdpSocketOptions) -> Option<UdpSocket> + Send + Sync>,
}

/// Creates a bind description over an explicit numeric IP address.
pub fn create_udp_socket_options(host: &str, port: u16) -> UdpSocketOptions {
    return UdpSocketOptions {
        host: host.to_string(),
        port,
    };
}

/// Binds on the supplied host. Returns no socket when the capability or the address is unavailable.
pub fn bind_udp_socket(
    host_socket_datagram: Option<&HostSocketDatagramCapability>,
    options: &UdpSocketOptions,
) -> Option<UdpSocket> {
    return (host_socket_datagram?.bind)(options);
}

/// Closes the backend socket and ends event delivery.
pub fn close_udp_socket(socket: &UdpSocket) {
    (socket.close)();
}

/// Retains the byte view from a received datagram.
pub fn get_udp_datagram_data(datagram: &UdpDatagram) -> ArrayBufferView {
    return datagram.data.clone();
}

pub fn get_udp_datagram_host(datagram: &UdpDatagram) -> &str {
    return &datagram.host;
}

pub fn get_udp_datagram_port(datagram: &UdpDatagram) -> u16 {
    return datagram.port;
}

pub fn get_udp_socket_local_host(socket: &UdpSocket) -> &str {
    return &socket.local_host;
}

pub fn get_udp_socket_local_port(socket: &UdpSocket) -> u16 {
    return socket.local_port;
}

/// Sends one complete datagram to a numeric IP address and nonzero port.
pub fn send_udp_datagram(
    socket: &UdpSocket,
    host: &str,
    port: u16,
    data: &ArrayBufferView,
) -> bool {
    return port != 0 && (socket.send)(host, port, data);
}
