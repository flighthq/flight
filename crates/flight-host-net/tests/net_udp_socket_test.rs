use std::sync::{Arc, mpsc};
use std::time::Duration;

use flight_buffer::{
    ArrayBufferViewKind, create_array_buffer_from_bytes, create_array_buffer_view,
    get_array_buffer_storage,
};
use flight_host_net::{
    create_net_host, create_net_host_socket_datagram_capability, destroy_net_host,
};
use flight_signals::connect_signal;
use flight_socket::{
    bind_udp_socket, close_udp_socket, create_udp_socket_options, get_udp_datagram_data,
    get_udp_datagram_host, get_udp_datagram_port, get_udp_socket_local_port, send_udp_datagram,
};

mod create_net_host_socket_datagram_capability {
    use super::*;

    #[test]
    fn preserves_packet_boundaries_source_and_close() {
        let mut host = create_net_host(None);
        let capability = create_net_host_socket_datagram_capability(&host);
        let options = create_udp_socket_options("127.0.0.1", 0);
        let first = bind_udp_socket(Some(&capability), &options).unwrap();
        let second = bind_udp_socket(Some(&capability), &options).unwrap();
        let (send, receive) = mpsc::channel();
        connect_signal(
            &second.on_udp_datagram,
            Arc::new(move |datagram| {
                let _ = send.send(datagram.clone());
            }),
            None,
        );
        let (closed, close_result) = mpsc::channel();
        connect_signal(
            &second.on_udp_socket_close,
            Arc::new(move |_: &()| {
                let _ = closed.send(());
            }),
            None,
        );
        let buffer = create_array_buffer_from_bytes(Box::new([9, 1, 2, 8]));
        let data =
            create_array_buffer_view(&buffer, 1, 2, ArrayBufferViewKind::Uint8Array).unwrap();
        let empty =
            create_array_buffer_view(&buffer, 0, 0, ArrayBufferViewKind::Uint8Array).unwrap();

        let port = get_udp_socket_local_port(&second);
        for packet in [&data, &empty] {
            assert!(send_udp_datagram(&first, "127.0.0.1", port, packet));
            let received = receive.recv_timeout(Duration::from_secs(2)).unwrap();
            assert_eq!(get_udp_datagram_host(&received), "127.0.0.1");
            assert_eq!(
                get_udp_datagram_port(&received),
                get_udp_socket_local_port(&first)
            );
            let bytes = get_udp_datagram_data(&received);
            assert_eq!(bytes.byte_length, packet.byte_length);
            let storage = get_array_buffer_storage(&bytes.buffer);
            let expected = if packet.byte_length == 0 {
                &[][..]
            } else {
                &[1, 2][..]
            };
            assert_eq!(&storage.read().unwrap()[..], expected);
        }
        close_udp_socket(&first);
        assert!(!send_udp_datagram(&first, "127.0.0.1", port, &data));
        destroy_net_host(&mut host);
        close_result.recv_timeout(Duration::from_secs(2)).unwrap();
        close_udp_socket(&second);
        assert!(close_result.try_recv().is_err());
        assert!(bind_udp_socket(Some(&capability), &options).is_none());
    }
}
