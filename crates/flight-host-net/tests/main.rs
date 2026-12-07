mod support;
#[cfg(feature = "https")]
mod support_tls;

#[path = "explain_net_host_response_test.rs"]
mod flight_host_net_explain_net_host_response_test;
#[path = "loopback_fetch_test.rs"]
mod flight_host_net_loopback_fetch_test;
#[path = "net_host_test.rs"]
mod flight_host_net_net_host_test;
#[path = "net_socket_resolution_test.rs"]
mod flight_host_net_net_socket_resolution_test;
#[path = "net_tcp_socket_test.rs"]
mod flight_host_net_net_tcp_socket_test;
#[cfg(feature = "https")]
#[path = "net_tls_socket_test.rs"]
mod flight_host_net_net_tls_socket_test;
#[path = "net_udp_socket_test.rs"]
mod flight_host_net_net_udp_socket_test;

#[cfg(feature = "cookies")]
mod net_transport_cookies_test;
