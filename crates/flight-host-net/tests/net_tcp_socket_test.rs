use std::sync::{Arc, mpsc};
use std::time::Duration;

use flight_host_net::{
    create_net_host, create_net_host_socket_listener_capability,
    create_net_host_socket_tcp_capability, destroy_net_host,
};
use flight_signals::connect_signal;
use flight_socket::{
    TcpSocketAccepted, close_tcp_socket_connection, close_tcp_socket_listener, connect_tcp_socket,
    create_tcp_socket_options, get_tcp_socket_accepted_host, get_tcp_socket_listener_local_port,
    listen_tcp_socket, take_tcp_socket_connection,
};
use flight_stream::{read_readable_stream, write_writable_stream};

use crate::support::block_on_within;

mod create_net_host_socket_listener_capability {
    use super::*;

    #[test]
    fn accepted_streams_exchange_bytes_and_outlive_the_listener() {
        let mut host = create_net_host(None);
        let listener_capability = create_net_host_socket_listener_capability(&host);
        let connect_capability = create_net_host_socket_tcp_capability(&host);
        let listener = listen_tcp_socket(
            Some(&listener_capability),
            &create_tcp_socket_options("127.0.0.1", 0),
        )
        .unwrap();
        let (send, receive) = mpsc::channel();
        connect_signal(
            &listener.on_tcp_socket_accepted,
            Arc::new(move |accepted: &TcpSocketAccepted| {
                let _ = send.send(accepted.clone());
            }),
            None,
        );
        let duration = Duration::from_secs(3);
        let options = create_tcp_socket_options(
            "127.0.0.1",
            get_tcp_socket_listener_local_port(&listener).into(),
        );
        let mut client = block_on_within(
            "client connection",
            duration,
            connect_tcp_socket(Some(&connect_capability), &options),
        )
        .unwrap();
        let accepted = receive.recv_timeout(duration).unwrap();
        assert_eq!(get_tcp_socket_accepted_host(&accepted), "127.0.0.1");
        let mut server = take_tcp_socket_connection(&accepted).unwrap();
        assert!(take_tcp_socket_connection(&accepted).is_none());
        close_tcp_socket_listener(&listener);

        let (closed, close_result) = mpsc::channel();
        connect_signal(
            server.on_tcp_socket_connection_close.as_ref().unwrap(),
            Arc::new(move |_: &()| {
                let _ = closed.send(());
            }),
            None,
        );
        block_on_within("client to accepted stream", duration, async {
            let sent = [0, 89, 255, 4, 10];
            let mut received = [0; 5];
            let mut offset = 0;
            while offset < sent.len() {
                let count = write_writable_stream(&mut client.writable, &sent[offset..])
                    .await
                    .unwrap();
                assert_ne!(count, 0);
                offset += count;
            }
            offset = 0;
            while offset < received.len() {
                let count = read_readable_stream(&mut received[offset..], &mut server.readable)
                    .await
                    .unwrap();
                assert_ne!(count, 0);
                offset += count;
            }
            assert_eq!(received, sent);
        });
        close_tcp_socket_connection(&client);
        destroy_net_host(&mut host);
        close_result.recv_timeout(duration).unwrap();
        assert!(listen_tcp_socket(Some(&listener_capability), &options).is_none());
    }
}
