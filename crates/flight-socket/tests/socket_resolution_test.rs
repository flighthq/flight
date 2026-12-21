//! flight-compiler: target-native

use std::future::{Future, ready};
use std::sync::Arc;
use std::task::{Context, Poll, Waker};

use flight_entity::FlightErrorKind;
use flight_socket::{HostSocketResolutionCapability, resolve_socket_hostname};

fn settle<F: Future>(future: F) -> F::Output {
    let mut future = std::pin::pin!(future);
    match future
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
    {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("a fixture resolver should settle immediately"),
    }
}

mod resolve_socket_hostname {
    use super::*;

    #[test]
    fn dispatches_to_the_supplied_resolver_and_rejects_absence() {
        let resolver = HostSocketResolutionCapability {
            provider: Arc::new(()),
            resolve_hostname: Arc::new(|hostname| {
                assert_eq!(hostname, "localhost");
                Box::pin(ready(Ok(vec!["::1".into(), "127.0.0.1".into()])))
            }),
        };
        assert_eq!(
            settle(resolve_socket_hostname(Some(&resolver), "localhost")).unwrap(),
            ["::1", "127.0.0.1"]
        );
        assert_eq!(
            settle(resolve_socket_hostname(None, "localhost"))
                .unwrap_err()
                .kind,
            FlightErrorKind::NotSupportedError
        );
        assert_eq!(
            settle(resolve_socket_hostname(Some(&resolver), "a b"))
                .unwrap_err()
                .kind,
            FlightErrorKind::SyntaxError
        );
    }
}
