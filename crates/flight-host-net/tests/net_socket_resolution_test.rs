use std::net::IpAddr;
use std::time::Duration;

use flight_entity::FlightErrorKind;
use flight_host_net::{
    create_net_host, create_net_host_socket_resolution_capability, destroy_net_host,
};
use flight_socket::resolve_socket_hostname;

use crate::support::block_on_within;

mod create_net_host_socket_resolution_capability {
    use super::*;

    #[test]
    fn resolves_localhost_and_numeric_addresses_until_the_owner_closes() {
        let mut host = create_net_host(None);
        let resolver = create_net_host_socket_resolution_capability(&host);
        for hostname in ["localhost", "127.0.0.1", "::1"] {
            let addresses = block_on_within(
                hostname,
                Duration::from_secs(5),
                resolve_socket_hostname(Some(&resolver), hostname),
            )
            .unwrap();
            assert!(!addresses.is_empty());
            assert!(
                addresses
                    .iter()
                    .all(|address| address.parse::<IpAddr>().unwrap().is_loopback())
            );
            if hostname != "localhost" {
                assert_eq!(addresses, [hostname]);
            }
        }

        destroy_net_host(&mut host);
        let error = block_on_within(
            "closed host",
            Duration::from_secs(5),
            resolve_socket_hostname(Some(&resolver), "127.0.0.1"),
        )
        .unwrap_err();
        assert_eq!(error.kind, FlightErrorKind::NotReadableError);
    }
}
