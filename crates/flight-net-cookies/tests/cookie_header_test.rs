use flight_net_cookies::{
    create_cookie_pair, format_cookie_header, format_set_cookie_header, parse_cookie_header,
    parse_set_cookie_header,
};

#[test]
fn cookie_header_round_trips_order_quotes_and_duplicate_names() {
    assert!(create_cookie_pair("x y", "ok").is_none());
    assert!(create_cookie_pair("x", "a,b").is_none());
    assert_eq!(create_cookie_pair("x", "\"q\"").unwrap().value, "\"q\"");
    let pairs = parse_cookie_header("theme=\"dark\"; id=a=b; id=").unwrap();
    assert_eq!(pairs[0].name, "theme");
    assert_eq!(pairs[1].value, "a=b");
    assert_eq!(
        format_cookie_header(&pairs).as_deref(),
        Some("theme=\"dark\"; id=a=b; id=")
    );
    assert!(parse_cookie_header("id=a\r\nNext=x").is_none());
}

#[test]
fn set_cookie_header_normalizes_expires_and_retains_flags() {
    let cookie = parse_set_cookie_header(
        "token=abc; expires=Thu, 01-Jan-70 00:00:01 GMT; HttpOnly; secure; Max-Age=42; Path=/app; SameSite=Lax"
    ).unwrap();
    assert_eq!(cookie.expires, Some(1));
    assert_eq!(cookie.max_age, Some(42));
    assert_eq!(
        format_set_cookie_header(&cookie).as_deref(),
        Some(
            "token=abc; Expires=Thu, 01 Jan 1970 00:00:01 GMT; HttpOnly; Max-Age=42; Path=/app; SameSite=Lax; Secure"
        ),
    );
    assert_eq!(
        parse_set_cookie_header("id=1; Expires=Fri, 29 Feb 2100 00:00:00 GMT")
            .unwrap()
            .expires,
        None
    );
}
