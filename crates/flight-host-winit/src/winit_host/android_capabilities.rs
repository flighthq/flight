//! flight-compiler: rust-only

use std::sync::{Arc, RwLock};

use flight_buffer::create_array_buffer_from_bytes;
use flight_host::ProviderRef;
use flight_keyboard::{HostSoftKeyboardVisibilityCapability, SoftKeyboardVisibilityResult};
use flight_net::{HostNetCapability, NetResponse, NetResponseBody, NetResponseType};
use flight_stream::is_abort_signal_aborted;

fn asset_path(url: &str) -> Option<&str> {
    let path = url.strip_prefix("asset:///")?;
    if path.contains(['\0', '\\', '?', '#'])
        || path.split('/').any(|part| matches!(part, "" | "." | ".."))
    {
        return None;
    }
    return Some(path);
}

pub(super) fn asset_capability(
    provider: ProviderRef,
    read: impl Fn(&str) -> Option<Vec<u8>> + Send + Sync + 'static,
) -> HostNetCapability {
    let read = Arc::new(read);
    return HostNetCapability {
        provider,
        send_net_request: Arc::new(move |request, options| {
            let read = read.clone();
            let request = request.read().unwrap().clone();
            let signal = options.and_then(|value| value.read().unwrap().signal.clone());
            return Box::pin(async move {
                let aborted = || signal.as_ref().is_some_and(is_abort_signal_aborted);
                let mut response = NetResponse {
                    status: 0,
                    status_text: "Unsupported asset request".into(),
                    ok: false,
                    headers: Default::default(),
                    body: None,
                    url: request.url,
                };
                if aborted() {
                    response.status_text = "Aborted".into();
                } else if request.method == "GET"
                    && let Some(path) = asset_path(&response.url)
                    && matches!(
                        request.response_type,
                        None | Some(NetResponseType::ArrayBuffer | NetResponseType::Text)
                    )
                {
                    let bytes = read(path);
                    if aborted() {
                        response.status_text = "Aborted".into();
                    } else if let Some(bytes) = bytes {
                        response.body = Some(match request.response_type {
                            Some(NetResponseType::ArrayBuffer) => NetResponseBody::Buffer(
                                create_array_buffer_from_bytes(bytes.into_boxed_slice()),
                            ),
                            _ => {
                                NetResponseBody::Text(String::from_utf8_lossy(&bytes).into_owned())
                            }
                        });
                        response.status = 200;
                        response.status_text = "OK".into();
                        response.ok = true;
                    } else {
                        response.status = 404;
                        response.status_text = "Asset not found".into();
                    }
                }
                return Ok(Arc::new(RwLock::new(response)));
            });
        }),
    };
}

pub(super) fn keyboard_capability(
    request: impl Fn(bool) -> bool + Send + Sync + 'static,
) -> HostSoftKeyboardVisibilityCapability {
    let request = Arc::new(request);
    let operation = |show| {
        let request = request.clone();
        return Arc::new(move || -> flight_keyboard::SoftKeyboardVisibilityFuture {
            let request = request.clone();
            return Box::pin(async move {
                return Ok(if request(show) {
                    SoftKeyboardVisibilityResult::Ok
                } else {
                    SoftKeyboardVisibilityResult::OperationFailed
                });
            });
        });
    };
    return HostSoftKeyboardVisibilityCapability {
        show: operation(true),
        hide: operation(false),
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use flight_net::NetRequest;
    use futures::executor::block_on;

    #[test]
    fn reads_only_apk_paths() {
        let assets = asset_capability(Arc::new(()), |path| {
            assert_eq!(path, "data/a.txt");
            return Some(b"hello".to_vec());
        });
        let get = |url: &str| {
            let request = NetRequest {
                method: "GET".into(),
                url: url.into(),
                ..Default::default()
            };
            return block_on((assets.send_net_request)(
                Arc::new(RwLock::new(request)),
                None,
            ))
            .unwrap();
        };
        for url in ["file:///a", "asset:///../a", "asset:////a", "asset:///a?x"] {
            assert!(!get(url).read().unwrap().ok);
        }
        assert!(matches!(&get("asset:///data/a.txt").read().unwrap().body,
            Some(NetResponseBody::Text(text)) if text == "hello"));
    }

    #[test]
    fn binary_assets_preserve_bytes_and_honor_abort_before_read() {
        let assets = asset_capability(Arc::new(()), |path| {
            assert_eq!(path, "image.bin");
            return Some(vec![0, 255, 128]);
        });
        let request = |path: &str| {
            return Arc::new(RwLock::new(NetRequest {
                method: "GET".into(),
                url: format!("asset:///{path}"),
                response_type: Some(NetResponseType::ArrayBuffer),
                ..Default::default()
            }));
        };
        let loaded = block_on((assets.send_net_request)(request("image.bin"), None)).unwrap();
        let response = loaded.read().unwrap();
        let Some(NetResponseBody::Buffer(buffer)) = &response.body else {
            panic!("expected a binary asset");
        };
        let storage = flight_buffer::get_array_buffer_storage(buffer);
        assert_eq!(&**storage.read().unwrap(), &[0, 255, 128]);

        let controller = flight_stream::create_abort_controller();
        flight_stream::abort_controller(&controller, None);
        let options = flight_net::NetRequestOptions {
            signal: Some(controller.signal),
            ..Default::default()
        };
        let refused = block_on((assets.send_net_request)(
            request("must-not-open"),
            Some(Arc::new(RwLock::new(options))),
        ))
        .unwrap();
        let refused = refused.read().unwrap();
        assert!(!refused.ok && refused.body.is_none());
        assert_eq!(refused.status_text, "Aborted");
    }

    #[test]
    fn forwards_visibility_and_reports_refusal() {
        let keyboard = keyboard_capability(|visible| visible);
        assert_eq!(
            block_on((keyboard.show)()).unwrap(),
            SoftKeyboardVisibilityResult::Ok
        );
        assert_eq!(
            block_on((keyboard.hide)()).unwrap(),
            SoftKeyboardVisibilityResult::OperationFailed
        );
    }
}
