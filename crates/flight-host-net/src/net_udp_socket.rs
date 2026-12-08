//! Native UDP sockets backed by an operating system datagram endpoint.

use std::io::ErrorKind;
use std::net::{IpAddr, SocketAddr, UdpSocket as NativeUdpSocket};
use std::sync::{Arc, Mutex, RwLock, Weak};
use std::time::Duration;

use flight_buffer::{
    ArrayBufferViewKind, create_array_buffer_from_bytes, create_array_buffer_view,
    get_array_buffer_storage,
};
use flight_signals::{Signal, clear_signal, create_signal, emit_signal, retain_signal};
use flight_socket::{HostSocketDatagramCapability, UdpDatagram, UdpSocket, UdpSocketOptions};

use crate::{NetHost, net_transport::NetTransport};

struct NetUdpEndpoint {
    socket: Mutex<Option<NativeUdpSocket>>,
    datagrams: Signal<UdpDatagram>,
    closed: Signal<()>,
}

/// Supplies UDP bind/send and signal delivery. An opened socket closes when its owner closes.
// flight-lint: allow(conform-extra) host-web has no UDP transport capability
pub fn create_net_host_socket_datagram_capability(host: &NetHost) -> HostSocketDatagramCapability {
    let transport = host.transport.clone();
    return HostSocketDatagramCapability {
        provider: host.provider.clone(),
        bind: Arc::new(move |options| bind_native_udp(&transport, options)),
    };
}

fn bind_native_udp(
    transport: &Arc<RwLock<Option<NetTransport>>>,
    options: &UdpSocketOptions,
) -> Option<UdpSocket> {
    if transport.read().unwrap().is_none() {
        return None;
    }
    let address = SocketAddr::new(options.host.parse::<IpAddr>().ok()?, options.port);
    let socket = NativeUdpSocket::bind(address).ok()?;
    let local = socket.local_addr().ok()?;
    socket
        .set_read_timeout(Some(Duration::from_millis(50)))
        .ok()?;
    socket
        .set_write_timeout(Some(Duration::from_millis(250)))
        .ok()?;
    let reader = socket.try_clone().ok()?;
    let owner = Arc::new(NetUdpEndpoint {
        socket: Mutex::new(Some(socket)),
        datagrams: create_signal(),
        closed: create_signal(),
    });
    let reader_owner = Arc::downgrade(&owner);
    let reader_transport = transport.clone();
    std::thread::Builder::new()
        .name("flight-udp-socket".into())
        .spawn(move || receive_native_udp(reader, reader_owner, reader_transport))
        .ok()?;

    let write_owner = owner.clone();
    let write_transport = transport.clone();
    return Some(UdpSocket {
        local_host: local.ip().to_string(),
        local_port: local.port(),
        on_udp_datagram: retain_signal(&owner.datagrams),
        on_udp_socket_close: retain_signal(&owner.closed),
        send: Arc::new(move |host, port, data| {
            let Ok(ip) = host.parse::<IpAddr>() else {
                return false;
            };
            if write_transport.read().unwrap().is_none() {
                return false;
            }
            let storage = get_array_buffer_storage(&data.buffer);
            let storage = storage.read().unwrap();
            let Some(end) = data.byte_offset.checked_add(data.byte_length) else {
                return false;
            };
            let Some(data) = storage.get(data.byte_offset..end) else {
                return false;
            };
            let socket = write_owner.socket.lock().unwrap();
            return socket.as_ref().is_some_and(|socket| {
                socket
                    .send_to(data, SocketAddr::new(ip, port))
                    .is_ok_and(|sent| sent == data.len())
            });
        }),
        close: Arc::new(move || close_native_udp(&owner)),
    });
}

fn close_native_udp(owner: &NetUdpEndpoint) {
    let open = owner.socket.lock().unwrap().take();
    if open.is_some() {
        drop(open);
        clear_signal(&owner.datagrams);
        emit_signal(&owner.closed, &());
        clear_signal(&owner.closed);
    }
}

fn receive_native_udp(
    socket: NativeUdpSocket,
    owner: Weak<NetUdpEndpoint>,
    transport: Arc<RwLock<Option<NetTransport>>>,
) {
    // A single buffer large enough for the largest ordinary UDP datagram avoids truncation and
    // preserves packet boundaries even when receive and send are on different threads.
    let mut bytes = vec![0u8; 65_536];
    loop {
        let Some(active) = owner.upgrade() else {
            return;
        };
        if transport.read().unwrap().is_none() {
            close_native_udp(&active);
            return;
        }
        if active.socket.lock().unwrap().is_none() {
            return;
        }
        drop(active);
        let received = socket.recv_from(&mut bytes);
        let Some(active) = owner.upgrade() else {
            return;
        };
        match received {
            Ok((count, source)) => {
                if transport.read().unwrap().is_some() && active.socket.lock().unwrap().is_some() {
                    let buffer = create_array_buffer_from_bytes(bytes[..count].into());
                    let data = create_array_buffer_view(
                        &buffer,
                        0,
                        count,
                        ArrayBufferViewKind::Uint8Array,
                    )
                    .expect("a datagram view fits its owned packet buffer");
                    emit_signal(
                        &active.datagrams,
                        &UdpDatagram {
                            data,
                            host: source.ip().to_string(),
                            port: source.port(),
                        },
                    );
                }
            }
            Err(error)
                if matches!(
                    error.kind(),
                    ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted
                ) => {}
            Err(_) => {
                close_native_udp(&active);
                return;
            }
        }
    }
}
