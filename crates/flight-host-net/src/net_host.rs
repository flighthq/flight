//! Net host lifetime and capability getters.

use std::sync::{Arc, RwLock};
use std::time::Instant;

use flight_buffer::{ArrayBufferViewKind, create_array_buffer_view, get_array_buffer_byte_length};
use flight_connectivity::{
    HostConnectivityReachabilityCapability, create_connectivity_reachability,
};
use flight_entity::{FlightError, FlightErrorKind, Record, Unknown, set_record_value};
use flight_font::HostFontUrlFetchCapability;
use flight_net::{
    HostNetCapabilities, HostNetCapability, NetRequest, NetRequestOptions, NetResponseBody,
    NetResponseType,
};

use crate::net_host_request::send_net_host_request;
use crate::net_transport::{close_net_transport, create_net_transport};
use crate::types::*;

/// The provider value behind a net host's capabilities: identity only, no state.
struct NetHostProvider;

/// Creates a net host with its own connection pool. Creation opens no connection and cannot fail.
pub fn create_net_host(options: Option<&NetHostOptions>) -> NetHost {
    let options = options.copied().unwrap_or_else(create_net_host_options);
    let transport = Arc::new(RwLock::new(Some(create_net_transport(
        options.max_idle_connections,
        options.redirect_limit,
        options.max_response_bytes,
    ))));
    let request_transport = transport.clone();
    let provider: flight_host::ProviderRef = Arc::new(NetHostProvider);
    let http = HostNetCapability {
        provider: provider.clone(),
        send_net_request: Arc::new(move |request, options| {
            return send_net_host_request(&request_transport, request, options);
        }),
    };
    return NetHost {
        capabilities: HostNetCapabilities {
            http: Some(http.clone()),
        },
        http,
        provider,
        transport,
    };
}

/// Creates an owned font URL fetch capability that shares the host's HTTP pool and shutdown, for
/// the URL font loads of a loader that constructs faces from bytes only. Each URL is fetched with
/// one GET as an array buffer and resolves to a view of the whole body. A transport failure, a
/// non-2xx status, or a destroyed host rejects with a `NotReadableError` naming the URL, so the
/// loader falls back to the next source.
// flight-lint: allow(conform-extra) Native-only HTTP host adapter: the byte fetch a native font loader takes beside it; TypeScript hosts load font URLs natively
pub fn create_net_host_font_url_fetch_capability(host: &NetHost) -> HostFontUrlFetchCapability {
    let send_net_request = host.http.send_net_request.clone();
    return HostFontUrlFetchCapability {
        fetch_font_url: Arc::new(move |url| {
            let send_net_request = send_net_request.clone();
            let url = url.to_string();
            return Box::pin(async move {
                let request = Arc::new(RwLock::new(NetRequest {
                    method: "GET".to_string(),
                    url: url.clone(),
                    response_type: Some(NetResponseType::ArrayBuffer),
                    ..NetRequest::default()
                }));
                let response = send_net_request(request, None)
                    .await
                    .map_err(|error| return Some(Arc::new(error) as _))?;
                let response = response.read().unwrap();
                if !response.ok {
                    return Err(font_url_fetch_failure(
                        &url,
                        &format!("{} {}", response.status, response.status_text),
                    ));
                }
                let Some(NetResponseBody::Buffer(buffer)) = &response.body else {
                    return Err(font_url_fetch_failure(&url, "no array buffer body"));
                };
                let length = get_array_buffer_byte_length(buffer);
                return create_array_buffer_view(
                    buffer,
                    0,
                    length,
                    ArrayBufferViewKind::Uint8Array,
                )
                .ok_or_else(|| return font_url_fetch_failure(&url, "no array buffer body"));
            });
        }),
        provider: host.provider.clone(),
    };
}

/// The default options: 20 redirects, matching the Fetch standard's limit, and 10 idle connections.
pub fn create_net_host_options() -> NetHostOptions {
    return NetHostOptions {
        max_idle_connections: 10,
        redirect_limit: 20,
        max_response_bytes: usize::MAX,
    };
}

/// Creates an owned reachability capability that shares the host's HTTP pool and shutdown.
/// The probe issues a HEAD request with a default timeout of 5000 ms. A completed HTTP response
/// reports its latency in milliseconds and is reachable on a 2xx status. An abort, transport
/// failure, or expired or invalid timeout yields `reachable: false, latency: -1`.
// flight-lint: allow(conform-extra, hidden-state) Native-only HTTP host adapter measures round-trip latency with the monotonic clock.
pub fn create_net_host_reachability_capability(
    host: &NetHost,
) -> HostConnectivityReachabilityCapability {
    let send_net_request = host.http.send_net_request.clone();
    return HostConnectivityReachabilityCapability {
        detect_reachability: Arc::new(move |options, _| {
            let send_net_request = send_net_request.clone();
            return Box::pin(async move {
                let timeout = options.timeout.unwrap_or(5000.0);
                let mut out = create_connectivity_reachability();
                if !timeout.is_finite() || timeout <= 0.0 {
                    return Ok(out);
                }

                let mut headers = Record::default();
                set_record_value(
                    &mut headers,
                    "cache-control".to_string(),
                    "no-store".to_string(),
                );
                let request = Arc::new(RwLock::new(NetRequest {
                    method: "HEAD".to_string(),
                    url: options.url,
                    headers: Some(Arc::new(RwLock::new(headers))),
                    timeout_ms: Some(timeout),
                    ..NetRequest::default()
                }));
                let request_options = options.signal.map(|signal| {
                    return Arc::new(RwLock::new(NetRequestOptions {
                        signal: Some(signal),
                        progress: None,
                    }));
                });
                let started = Instant::now();
                if let Ok(response) = send_net_request(request, request_options).await {
                    let response = response.read().unwrap();
                    if response.status != 0 {
                        out.reachable = response.ok;
                        out.latency = started.elapsed().as_secs_f32() * 1000.0;
                    }
                }
                return Ok(out);
            });
        }),
    };
}

/// Shuts the host's connection pool down now, closing every pooled connection, idle or in use. A
/// request in flight is interrupted and resolves promptly to the `host destroyed` sentinel, as does
/// every request sent afterwards, without touching the network. Repeat calls are
/// no-ops.
pub fn destroy_net_host(host: &mut NetHost) {
    let transport = host.transport.write().unwrap().take();
    if let Some(transport) = transport {
        close_net_transport(transport);
    }
}

fn font_url_fetch_failure(url: &str, reason: &str) -> Unknown {
    return Some(Arc::new(FlightError {
        kind: FlightErrorKind::NotReadableError,
        message: format!("font URL fetch failed for {url}: {reason}"),
    }));
}

/// The net capability group, with its `http` slot filled, for consumers that take the group.
pub fn get_net_host_capabilities(host: &NetHost) -> &HostNetCapabilities {
    return &host.capabilities;
}

/// The HTTP capability. Borrowed: clones share the host's connection pool.
pub fn get_net_host_capability(host: &NetHost) -> &HostNetCapability {
    return &host.http;
}

/// The provider identity every capability this host fills carries.
pub fn get_net_host_provider(host: &NetHost) -> &flight_host::ProviderRef {
    return &host.provider;
}

pub fn is_net_host_destroyed(host: &NetHost) -> bool {
    return host.transport.read().unwrap().is_none();
}
