//! An opt-in native HTTP capability whose requests select cookies anew at each hop.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use flight_net::HostNetCapability;
use flight_net_cookies::{CookieJar, format_cookie_jar_header, store_cookie_jar_set_cookie};
use ureq::http;
use url::Url;

use crate::net_host_request::send_net_host_request_inner;
use crate::net_transport::{
    NetTransport, NetTransportRedirect, NetTransportRequest, build_net_transport_request,
    is_net_transport_redirect_status, perform_net_transport_request,
};
use crate::types::{NetHost, NetHostResponseExplanationReason};

/// Selects a caller-owned jar for requests sent through the returned capability. The capability
/// shares its host's pool and lifetime. Each HTTP hop gets its Cookie field from the jar.
/// Requests with credentials set to Omit keep the ordinary HTTP path.
pub fn create_net_host_cookie_capability(host: &NetHost, jar: &CookieJar) -> HostNetCapability {
    let transport = host.transport.clone();
    let jar = jar.clone();
    return HostNetCapability {
        provider: host.provider.clone(),
        send_net_request: Arc::new(move |request, options| {
            return send_net_host_request_inner(&transport, request, options, Some(jar.clone()));
        }),
    };
}

pub(crate) fn request_net_transport_with_cookies(
    transport: &NetTransport,
    mut request: NetTransportRequest,
    jar: &CookieJar,
    cancelled: &AtomicBool,
) -> Result<http::Response<ureq::Body>, NetHostResponseExplanationReason> {
    let mut url =
        Url::parse(&request.url).map_err(|_| NetHostResponseExplanationReason::InvalidRequest)?;
    validate_cookie_request_url(&mut url)?;
    // The jar is the sole source of Cookie fields for this capability. The effective URL also
    // determines the Host field, so a caller-supplied override cannot redirect a jar's cookies.
    request.headers.retain(|(name, _)| {
        !name.eq_ignore_ascii_case("cookie") && !name.eq_ignore_ascii_case("host")
    });
    let start = Instant::now();
    let mut followed = 0;
    loop {
        if cancelled.load(Ordering::SeqCst) {
            return Err(NetHostResponseExplanationReason::Aborted);
        }
        let timeout = request
            .timeout
            .map(|timeout| timeout.saturating_sub(start.elapsed()));
        if timeout.is_some_and(|timeout| timeout.is_zero()) {
            return Err(NetHostResponseExplanationReason::Timeout);
        }
        let mut headers = request.headers.clone();
        let cookie = format_cookie_jar_header(jar, url.as_str(), get_cookie_clock_seconds());
        if !cookie.is_empty() {
            headers.push(("Cookie".to_string(), cookie));
        }
        let http_request = build_net_transport_request(
            &request.method,
            url.as_str(),
            &headers,
            request.body.clone().unwrap_or_default(),
        )?;
        let response = perform_net_transport_request(transport, http_request, 0, false, timeout)?;
        let now = get_cookie_clock_seconds();
        for value in response.headers().get_all(http::header::SET_COOKIE) {
            if let Ok(value) = value.to_str() {
                store_cookie_jar_set_cookie(jar, url.as_str(), value, now);
            }
        }

        let status = response.status();
        if !is_net_transport_redirect_status(status)
            || request.redirect == NetTransportRedirect::Return
        {
            return Ok(response);
        }
        if request.redirect == NetTransportRedirect::Reject {
            return Err(NetHostResponseExplanationReason::RedirectRejected);
        }
        let Some(location) = response.headers().get(http::header::LOCATION) else {
            return Ok(response);
        };
        if followed >= transport.redirect_limit {
            return Err(NetHostResponseExplanationReason::TooManyRedirects);
        }
        let mut next = location
            .to_str()
            .ok()
            .and_then(|location| url.join(location).ok())
            .ok_or(NetHostResponseExplanationReason::ProtocolError)?;
        validate_cookie_request_url(&mut next)?;
        if url.origin() != next.origin() {
            request.headers.retain(|(name, _)| {
                !name.eq_ignore_ascii_case("authorization")
                    && !name.eq_ignore_ascii_case("proxy-authorization")
            });
        }
        if (matches!(status.as_u16(), 301 | 302) && request.method == "POST")
            || (status.as_u16() == 303 && request.method != "HEAD")
        {
            request.method = "GET".to_string();
            request.body = None;
            request.headers.retain(|(name, _)| {
                !name.eq_ignore_ascii_case("content-encoding")
                    && !name.eq_ignore_ascii_case("content-language")
                    && !name.eq_ignore_ascii_case("content-length")
                    && !name.eq_ignore_ascii_case("content-location")
                    && !name.eq_ignore_ascii_case("content-type")
                    && !name.eq_ignore_ascii_case("transfer-encoding")
            });
        }
        url = next;
        followed += 1;
    }
}

fn get_cookie_clock_seconds() -> i64 {
    return match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(value) => value.as_secs().min(i64::MAX as u64) as i64,
        Err(error) => -(error.duration().as_secs().min(i64::MAX as u64) as i64),
    };
}

fn validate_cookie_request_url(url: &mut Url) -> Result<(), NetHostResponseExplanationReason> {
    if !matches!(url.scheme(), "http" | "https") {
        return Err(NetHostResponseExplanationReason::UnsupportedScheme);
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(NetHostResponseExplanationReason::InvalidRequest);
    }
    url.set_fragment(None);
    return Ok(());
}
