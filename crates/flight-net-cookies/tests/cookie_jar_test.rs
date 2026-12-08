use flight_net_cookies::{
    create_cookie_jar, format_cookie_jar_header, store_cookie_jar_set_cookie,
};

#[test]
fn cookie_jar_matches_domain_path_security_and_expiry() {
    let jar = create_cookie_jar("test\n*.branch.test\n!public.branch.test\nprivate.test");
    let url = "https://api.example.test/cart/add";
    assert!(store_cookie_jar_set_cookie(
        &jar,
        url,
        "id=all; Domain=.example.test; Path=/",
        20
    ));
    assert!(store_cookie_jar_set_cookie(
        &jar,
        url,
        "id=cart; Secure; Max-Age=2; Expires=Thu, 01 Jan 1970 00:00:00 GMT",
        20
    ));
    assert!(!store_cookie_jar_set_cookie(
        &jar,
        url,
        "bad=1; Domain=test",
        20
    ));
    assert!(!store_cookie_jar_set_cookie(
        &jar,
        "https://a.b.branch.test",
        "bad=1; Domain=b.branch.test",
        20
    ));
    assert!(store_cookie_jar_set_cookie(
        &jar,
        "https://a.public.branch.test",
        "ok=1; Domain=public.branch.test",
        20
    ));
    assert_eq!(format_cookie_jar_header(&jar, url, 21), "id=cart; id=all");
    assert_eq!(format_cookie_jar_header(&jar, url, 22), "id=all");
    assert_eq!(
        format_cookie_jar_header(&jar, "http://api.example.test/cart/add", 21),
        "id=all"
    );
    assert_eq!(
        format_cookie_jar_header(&jar, "https://api.example.test/cartoon", 21),
        "id=all"
    );
    assert_eq!(
        format_cookie_jar_header(&jar, "https://next.example.test/cart/", 21),
        "id=all"
    );
    assert_eq!(
        format_cookie_jar_header(&jar, "https://notexample.test/cart/", 21),
        ""
    );
    assert_eq!(
        format_cookie_jar_header(&create_cookie_jar("test"), url, 21),
        ""
    );
}

#[test]
fn cookie_jar_replacement_preserves_order_and_refuses_insecure_overwrites() {
    let jar = create_cookie_jar("test");
    let url = "https://site.test/";
    assert!(store_cookie_jar_set_cookie(
        &jar,
        url,
        "__Host-session=a; Path=/; Secure",
        40
    ));
    assert!(store_cookie_jar_set_cookie(&jar, url, "second=b", 40));
    assert!(!store_cookie_jar_set_cookie(
        &jar,
        "http://site.test/",
        "__Host-session=c; Path=/",
        41
    ));
    assert!(!store_cookie_jar_set_cookie(
        &jar,
        url,
        "__Host-session=c; Domain=site.test; Secure; Path=/",
        41
    ));
    assert!(store_cookie_jar_set_cookie(
        &jar,
        url,
        "__Host-session=c; Secure; Path=/",
        41
    ));
    assert_eq!(
        format_cookie_jar_header(&jar, url, 41),
        "__Host-session=c; second=b"
    );
    assert!(store_cookie_jar_set_cookie(
        &jar,
        url,
        "__Host-session=; Secure; Path=/; Max-Age=0",
        42
    ));
    assert_eq!(format_cookie_jar_header(&jar, url, 42), "second=b");
}

#[test]
fn cookie_jar_uses_the_response_hosts_public_suffix_and_defaults_to_host_only() {
    let jar = create_cookie_jar("test\n*.branch.test\n!public.branch.test");
    let url = "https://shop.public.branch.test";
    assert!(!store_cookie_jar_set_cookie(
        &jar,
        url,
        "bad=1; Domain=branch.test",
        0
    ));
    assert!(store_cookie_jar_set_cookie(
        &jar,
        url,
        "ok=1; Domain=public.branch.test",
        0
    ));
    let missing_data = create_cookie_jar("");
    assert!(!store_cookie_jar_set_cookie(
        &missing_data,
        url,
        "bad=1; Domain=public.branch.test",
        0
    ));
    assert!(store_cookie_jar_set_cookie(
        &missing_data,
        url,
        "local=1",
        0
    ));
    assert_eq!(format_cookie_jar_header(&missing_data, url, 0), "local=1");
    assert_eq!(
        format_cookie_jar_header(&missing_data, "https://elsewhere.public.branch.test", 0),
        ""
    );
}
