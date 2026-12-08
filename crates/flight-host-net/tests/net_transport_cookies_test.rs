use std::sync::Arc;

use flight_entity::{Record, set_record_value};
use flight_host_net::{create_net_host, create_net_host_cookie_capability};
use flight_net::{NetCredentials, send_net_request};
use flight_net_cookies::{create_cookie_jar, format_cookie_jar_header};

use crate::support::{
    Reply, TEST_DEADLINE, block_on_within, create_get_request, create_unguarded_net_state,
    ok_reply, start_loopback_server,
};

#[test]
fn cookie_capability_applies_separate_headers_before_following_and_respects_omit() {
    let server = start_loopback_server(Arc::new(|request| {
        if request.path == "/start" {
            return Reply::Full {
                status: 302,
                reason: "Found",
                headers: vec![
                    ("location", "/area/echo".to_string()),
                    (
                        "set-cookie",
                        "first=x; Expires=Tue, 02 Jan 2040 00:00:00 GMT; Path=/".to_string(),
                    ),
                    ("set-cookie", "second=y; Path=/area".to_string()),
                    ("set-cookie", "secure=z; Secure".to_string()),
                ],
                body: Vec::new(),
            };
        }
        return ok_reply(request.header("cookie").unwrap_or("").as_bytes());
    }));
    let host = create_net_host(None);
    let jar = create_cookie_jar("test");
    let capability = create_net_host_cookie_capability(&host, &jar);
    let state = create_unguarded_net_state();
    let first = create_get_request(&server.url("/start"));
    let response = block_on_within(
        "cookie redirect",
        TEST_DEADLINE,
        send_net_request(&capability, &first, None, &state),
    )
    .unwrap();
    assert_eq!(response.read().unwrap().status, 200);
    let received = server.received();
    assert_eq!(received.len(), 2);
    assert_eq!(received[0].header("cookie"), None);
    assert_eq!(received[1].header("cookie"), Some("second=y; first=x"));
    assert_eq!(
        format_cookie_jar_header(&jar, &server.url("/other"), 0),
        "first=x"
    );

    let omitted = create_get_request(&server.url("/area/echo"));
    omitted.write().unwrap().credentials = Some(NetCredentials::Omit);
    let response = block_on_within(
        "credential omission",
        TEST_DEADLINE,
        send_net_request(&capability, &omitted, None, &state),
    )
    .unwrap();
    assert_eq!(response.read().unwrap().status, 200);
    assert_eq!(server.received()[2].header("cookie"), None);
}

#[test]
fn cookie_capability_matches_the_redirect_host_and_strips_cross_origin_authorization() {
    let destination = start_loopback_server(Arc::new(|_| ok_reply(b"done")));
    let url = format!("http://localhost:{}/done", destination.port);
    let source = start_loopback_server(Arc::new(move |_| Reply::Full {
        status: 302,
        reason: "Found",
        headers: vec![
            ("location", url.clone()),
            ("set-cookie", "id=source; Path=/".into()),
        ],
        body: Vec::new(),
    }));
    let host = create_net_host(None);
    let jar = create_cookie_jar("test");
    let capability = create_net_host_cookie_capability(&host, &jar);
    let state = create_unguarded_net_state();
    let request = create_get_request(&source.url("/start"));
    let mut headers = Record::default();
    set_record_value(
        &mut headers,
        "Authorization".to_string(),
        "Bearer local-test".to_string(),
    );
    request.write().unwrap().headers = Some(Arc::new(std::sync::RwLock::new(headers)));
    let response = block_on_within(
        "cross-origin redirect",
        TEST_DEADLINE,
        send_net_request(&capability, &request, None, &state),
    )
    .unwrap();
    assert_eq!(response.read().unwrap().status, 200);
    assert_eq!(
        source.received()[0].header("authorization"),
        Some("Bearer local-test")
    );
    assert_eq!(destination.received()[0].header("authorization"), None);
    assert_eq!(destination.received()[0].header("cookie"), None);
    assert_eq!(
        format_cookie_jar_header(&jar, &source.url("/start"), 0),
        "id=source"
    );
}
