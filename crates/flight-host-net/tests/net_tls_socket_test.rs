use std::time::Duration;

use flight_buffer::{
    ArrayBufferViewKind, create_array_buffer_from_bytes, create_array_buffer_view,
};
use flight_host_net::{create_net_host, create_net_host_socket_tls_capability, destroy_net_host};
use flight_socket::{close_tcp_socket_connection, connect_tls_socket, create_tls_socket_options};
use flight_stream::{read_readable_stream, write_writable_stream};

use crate::support::block_on_within;
use crate::support_tls::{ECHO_SIZE, TLS_ROOT, start_tls_echo};

mod create_net_host_socket_tls_capability {
    use super::*;

    #[test]
    fn validates_trust_and_identity_and_exchanges_encrypted_bytes() {
        let server = start_tls_echo(3);
        let mut host = create_net_host(None);
        let capability = create_net_host_socket_tls_capability(&host).unwrap();
        let buffer = create_array_buffer_from_bytes(TLS_ROOT.into());
        let root =
            create_array_buffer_view(&buffer, 0, TLS_ROOT.len(), ArrayBufferViewKind::Uint8Array)
                .unwrap();
        let port = i32::from(server.port);
        let deadline = Duration::from_secs(5);

        let untrusted = create_tls_socket_options("127.0.0.1", port, "localhost", None);
        assert!(
            block_on_within(
                "untrusted peer",
                deadline,
                connect_tls_socket(Some(&capability), &untrusted)
            )
            .is_err()
        );
        let wrong_name =
            create_tls_socket_options("127.0.0.1", port, "elsewhere.invalid", Some(&root));
        assert!(
            block_on_within(
                "wrong server name",
                deadline,
                connect_tls_socket(Some(&capability), &wrong_name)
            )
            .is_err()
        );

        let options = create_tls_socket_options("127.0.0.1", port, "localhost", Some(&root));
        let mut socket = block_on_within(
            "TLS connect",
            deadline,
            connect_tls_socket(Some(&capability), &options),
        )
        .unwrap();
        block_on_within("TLS echo", deadline, async {
            let sent: [u8; ECHO_SIZE] = [0, 9, 42, 255, 3, 0];
            let mut offset = 0;
            while offset < sent.len() {
                let count = write_writable_stream(&mut socket.writable, &sent[offset..])
                    .await
                    .unwrap();
                assert_ne!(count, 0);
                offset += count;
            }
            let mut received = [0; ECHO_SIZE];
            offset = 0;
            while offset < received.len() {
                let count = read_readable_stream(&mut received[offset..], &mut socket.readable)
                    .await
                    .unwrap();
                assert_ne!(count, 0);
                offset += count;
            }
            assert_eq!(received, sent);
        });
        close_tcp_socket_connection(&socket);
        destroy_net_host(&mut host);
        assert!(
            block_on_within(
                "closed host",
                deadline,
                connect_tls_socket(Some(&capability), &options)
            )
            .is_err()
        );
        assert_eq!(server.worker.join().unwrap(), 1);
    }
}
