// flight-lint: allow-file(contract-vocabulary) D17 native image hosts call the host net and decode capabilities directly; failures throw as the host image capability contract does

use std::sync::{Arc, RwLock};

use base64::Engine;
use flight_buffer::get_array_buffer_storage;
use flight_entity::{get_record_value, throw_type_error};
use flight_image_codec::{DecodedImage, HostImageDecodeCapabilities};
use flight_net::{
    HostNetCapability, NetCredentials, NetRedirect, NetRequest, NetRequestOptions, NetResponseBody,
    NetResponseType,
};
use flight_stream::AbortSignal;

/// Decodes fetched image bytes with the decoder for `mime_type` (`image/png` or `image/jpeg`) and
/// checks the result with `validate_decoded_image_extent`. Throws a type error for any other MIME
/// type, a missing decoder, or an invalid decoded image.
pub async fn decode_fetched_image(
    capabilities: &HostImageDecodeCapabilities,
    bytes: Vec<u8>,
    mime_type: &str,
) -> DecodedImage {
    let slot = match mime_type {
        "image/jpeg" => capabilities.jpeg.as_ref(),
        "image/png" => capabilities.png.as_ref(),
        _ => None,
    }
    .unwrap_or_else(|| throw_type_error("native image response has an unsupported MIME type"));
    let decoded = (slot.decode)(bytes, None).await;
    validate_decoded_image_extent(&decoded);
    return decoded;
}

fn decode_image_data_url(data: &str) -> (Vec<u8>, String) {
    let Some((metadata, encoded)) = data.split_once(',') else {
        throw_type_error("image data URL is malformed");
    };
    let mut parts = metadata.split(';');
    let mime_type = parts.next().unwrap_or("").to_ascii_lowercase();
    if !matches!(mime_type.as_str(), "image/png" | "image/jpeg")
        || !parts.any(|part| part.eq_ignore_ascii_case("base64"))
    {
        throw_type_error("native image host accepts base64 PNG and JPEG data URLs");
    }
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .unwrap_or_else(|_| throw_type_error("image data URL has invalid base64"));
    return (bytes, mime_type);
}

/// Fetches an image URL's encoded bytes and MIME type. A `data:` URL must be base64 PNG or JPEG.
/// An `http:` or `https:` URL is a credential-free GET through `net` that follows redirects; its
/// MIME type is the response's `content-type`, or the bytes' PNG or JPEG signature when it has
/// none. Throws a type error for any other scheme, a malformed data URL, a rejected or failed
/// request, a body that is not bytes, or bytes that are neither PNG nor JPEG.
pub async fn fetch_image_url_bytes(
    net: &HostNetCapability,
    url: &str,
    signal: Option<AbortSignal>,
) -> (Vec<u8>, String) {
    if let Some(data) = url.strip_prefix("data:") {
        return decode_image_data_url(data);
    }
    if !url.starts_with("http://") && !url.starts_with("https://") {
        throw_type_error("native image host accepts only HTTP(S) and image data URLs");
    }
    let request = Arc::new(RwLock::new(NetRequest {
        method: "GET".to_string(),
        url: url.to_string(),
        headers: None,
        body: None,
        response_type: Some(NetResponseType::ArrayBuffer),
        timeout_ms: None,
        credentials: Some(NetCredentials::Omit),
        redirect: Some(NetRedirect::Follow),
    }));
    let options = Arc::new(RwLock::new(NetRequestOptions {
        progress: None,
        signal,
    }));
    let response = (net.send_net_request)(request, Some(options))
        .await
        .unwrap_or_else(|_| throw_type_error("native image request was rejected"));
    let response = response.read().unwrap();
    if !response.ok {
        throw_type_error("native image request failed");
    }
    let Some(NetResponseBody::Buffer(buffer)) = response.body.as_ref() else {
        throw_type_error("native image request did not return bytes");
    };
    let bytes = get_array_buffer_storage(buffer).read().unwrap().to_vec();
    let mime_type = get_record_value(&response.headers.read().unwrap(), "content-type")
        .map(|value| {
            value
                .split(';')
                .next()
                .unwrap_or("")
                .trim()
                .to_ascii_lowercase()
        })
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| sniff_image_mime_type(&bytes).to_string());
    return (bytes, mime_type);
}

fn sniff_image_mime_type(bytes: &[u8]) -> &'static str {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return "image/png";
    }
    if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        return "image/jpeg";
    }
    throw_type_error("native image response is not PNG or JPEG");
}

/// A decoded image's extent, after checking it is a non-empty RGBA image whose pixel count fits
/// its data. Throws a type error otherwise.
pub fn validate_decoded_image_extent(decoded: &DecodedImage) -> (u32, u32) {
    let Ok(width) = u32::try_from(decoded.width) else {
        throw_type_error("decoded image width exceeds the native image extent");
    };
    let Ok(height) = u32::try_from(decoded.height) else {
        throw_type_error("decoded image height exceeds the native image extent");
    };
    let Some(length) = decoded
        .width
        .checked_mul(decoded.height)
        .and_then(|pixels| pixels.checked_mul(4))
    else {
        throw_type_error("decoded image dimensions overflow");
    };
    if width == 0 || height == 0 || decoded.data.len() != length {
        throw_type_error("image decoder returned an invalid RGBA image");
    }
    return (width, height);
}
