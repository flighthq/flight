use std::future::ready;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::Instant;

use base64::Engine;
use flight_buffer::{
    Blob, BlobArrayBufferReader, create_array_buffer_from_bytes, create_blob,
    get_array_buffer_storage, read_blob_array_buffer,
};
use flight_entity::{FlightError, FlightErrorKind};
use flight_host::{HostImageSource, ProviderRef};
use flight_host_net::{
    create_net_host, create_net_host_options, destroy_net_host, get_net_host_capability,
};
use flight_host_video_codecs::{
    create_video_codecs_host, create_video_codecs_host_options, dispose_video_codecs_host,
    get_video_codecs_host_decode_capabilities,
};
use flight_net::{
    HostNetCapability, NetCredentials, NetRedirect, NetRequest, NetRequestOptions, NetResponseBody,
    NetResponseType,
};
use flight_stream::{AbortSignal, create_abort_controller, is_abort_signal_aborted};
use flight_video::{HostVideoCapability, VideoResourceLoadOptions};
use flight_video_codec::{DecodedVideo, HostVideoDecodeCapabilities};

use crate::playback_session::{
    create_video_session, get_video_session_current_frame_index, get_video_session_current_time,
    get_video_session_duration, get_video_session_height, get_video_session_looped,
    get_video_session_muted, get_video_session_playback_rate, get_video_session_volume,
    get_video_session_width, is_video_session_ready, is_video_session_released,
    pause_video_session, play_video_session, release_video_session,
    set_video_session_current_time, set_video_session_looped, set_video_session_muted,
    set_video_session_playback_rate, set_video_session_volume,
};
use crate::types::{
    NativeVideoFrameSource, NativeVideoHost, NativeVideoHostState, NativeVideoObjectUrls,
    NativeVideoSession, NativeVideoSessionEntry, NativeVideoSourceFactory,
};

static NEXT_NATIVE_VIDEO_OBJECT_URL_NAMESPACE: AtomicU64 = AtomicU64::new(1);

#[cfg(test)]
mod tests {
    use base64::Engine;
    use flight_video_codec::{DecodedVideo, DecodedVideoFrame};

    use super::*;

    #[test]
    fn data_urls_are_rejected_at_the_encoded_input_limit() {
        let encoded = base64::engine::general_purpose::STANDARD.encode([0u8; 9]);
        let url = format!("video/x-yuv4mpeg;base64,{encoded}");
        assert!(decode_data_url(&url, 8).is_err());
    }

    #[test]
    fn dropping_the_source_drops_an_unretained_session() {
        let host = create_test_native_video_host();
        let source = create_session_source(
            &host.state,
            DecodedVideo {
                frame_rate_den: 1,
                frame_rate_num: 1,
                frames: vec![DecodedVideoFrame {
                    data: vec![255, 0, 0, 255].into_boxed_slice(),
                }]
                .into_boxed_slice(),
                height: 1,
                width: 1,
            },
            false,
        )
        .unwrap();
        let session = host.state.sessions.lock().unwrap()[0].session.clone();

        drop(source);

        assert!(session.upgrade().is_none());
    }

    fn create_test_native_video_host() -> NativeVideoHost {
        return create_native_video_host(
            "test",
            Arc::new(|provider, source| HostImageSource {
                provider,
                handle: Arc::new(source),
            }),
        );
    }
}

struct NativeVideoHostProvider;

// flight-lint: allow(f64) D1: HostVideoCapability current time and duration are canonical JS-number seconds
fn create_capability(
    state: &Arc<NativeVideoHostState>,
    net: &HostNetCapability,
    decode: &HostVideoDecodeCapabilities,
) -> HostVideoCapability {
    let can_play_state = state.clone();
    let can_play_type = Arc::new(move |mime_type: &str| {
        return can_play_state.alive.load(Ordering::Acquire) && is_y4m_mime_type(mime_type);
    });

    let create_object_url_state = state.clone();
    let create_object_url = Arc::new(move |blob: &Arc<Blob>| {
        return register_blob_object_url(&create_object_url_state, blob);
    });
    let revoke_object_url_state = state.clone();
    let revoke_object_url = Arc::new(move |url: &str| {
        revoke_blob_object_url(&revoke_object_url_state, url);
    });

    let get_current_time_state = state.clone();
    let get_current_time = Arc::new(move |source: &Arc<HostImageSource>| {
        return get_session(&get_current_time_state, source).map_or(0.0, |value| {
            get_video_session_current_time(&value, (get_current_time_state.now)())
        });
    });
    let get_duration_state = state.clone();
    let get_duration = Arc::new(move |source: &Arc<HostImageSource>| {
        return get_session(&get_duration_state, source)
            .map_or(0.0, |value| get_video_session_duration(&value));
    });
    let get_height_state = state.clone();
    let get_height = Arc::new(move |source: &Arc<HostImageSource>| {
        return get_session(&get_height_state, source)
            .map_or(0.0, |value| get_video_session_height(&value) as f32);
    });
    let get_loop_state = state.clone();
    let get_loop = Arc::new(move |source: &Arc<HostImageSource>| {
        return get_session(&get_loop_state, source)
            .is_some_and(|value| get_video_session_looped(&value));
    });
    let get_muted_state = state.clone();
    let get_muted = Arc::new(move |source: &Arc<HostImageSource>| {
        return get_session(&get_muted_state, source)
            .is_some_and(|value| get_video_session_muted(&value));
    });
    let get_playback_rate_state = state.clone();
    let get_playback_rate = Arc::new(move |source: &Arc<HostImageSource>| {
        return get_session(&get_playback_rate_state, source)
            .map_or(0.0, |value| get_video_session_playback_rate(&value));
    });
    let get_volume_state = state.clone();
    let get_volume = Arc::new(move |source: &Arc<HostImageSource>| {
        return get_session(&get_volume_state, source)
            .map_or(0.0, |value| get_video_session_volume(&value));
    });
    let get_width_state = state.clone();
    let get_width = Arc::new(move |source: &Arc<HostImageSource>| {
        return get_session(&get_width_state, source)
            .map_or(0.0, |value| get_video_session_width(&value) as f32);
    });
    let is_ready_state = state.clone();
    let is_ready = Arc::new(move |source: &Arc<HostImageSource>| {
        return get_session(&is_ready_state, source)
            .is_some_and(|value| is_video_session_ready(&value));
    });

    let load_state = state.clone();
    let load_net = net.clone();
    let load_decode = decode.clone();
    let load_url = Arc::new(
        move |url: &str,
              options: Option<&VideoResourceLoadOptions>,
              signal: Option<&AbortSignal>| {
            let state = load_state.clone();
            let net = load_net.clone();
            let decode = load_decode.clone();
            let url = url.to_string();
            let muted = options.and_then(|value| value.muted).unwrap_or(false);
            let signal = signal.cloned();
            return Box::pin(async move {
                if !state.alive.load(Ordering::Acquire) {
                    return Err(video_error("native video host has been destroyed"));
                }
                let bytes = load_encoded_video(&state, &net, &url, signal.clone()).await?;
                let decoded = decode_video(&decode, bytes, signal).await?;
                if !state.alive.load(Ordering::Acquire) {
                    return Err(video_error("native video host was destroyed during load"));
                }
                return create_session_source(&state, decoded, muted);
            }) as flight_video::VideoProviderFuture<Arc<HostImageSource>>;
        },
    );

    let pause_state = state.clone();
    let pause = Arc::new(move |source: &Arc<HostImageSource>| {
        if let Some(session) = get_session(&pause_state, source) {
            pause_video_session(&session, (pause_state.now)());
        }
    });
    let play_state = state.clone();
    let play = Arc::new(move |source: &Arc<HostImageSource>| {
        let result = get_session(&play_state, source)
            .filter(|session| play_video_session(session, (play_state.now)()))
            .map(|_| ())
            .ok_or_else(|| video_error("video element is released or belongs to another provider"));
        return Box::pin(ready(result)) as flight_video::VideoProviderFuture<()>;
    });
    let release_state = state.clone();
    let release_element = Arc::new(move |source: &Arc<HostImageSource>| {
        release_session(&release_state, source);
    });

    let set_current_time_state = state.clone();
    let set_current_time = Arc::new(move |source: &Arc<HostImageSource>, value: f64| {
        if let Some(session) = get_session(&set_current_time_state, source) {
            set_video_session_current_time(&session, value, (set_current_time_state.now)());
        }
    });
    let set_loop_state = state.clone();
    let set_loop = Arc::new(move |source: &Arc<HostImageSource>, value: bool| {
        if let Some(session) = get_session(&set_loop_state, source) {
            set_video_session_looped(&session, value);
        }
    });
    let set_muted_state = state.clone();
    let set_muted = Arc::new(move |source: &Arc<HostImageSource>, value: bool| {
        if let Some(session) = get_session(&set_muted_state, source) {
            set_video_session_muted(&session, value);
        }
    });
    let set_playback_rate_state = state.clone();
    let set_playback_rate = Arc::new(move |source: &Arc<HostImageSource>, value: f32| {
        if let Some(session) = get_session(&set_playback_rate_state, source) {
            set_video_session_playback_rate(&session, value, (set_playback_rate_state.now)());
        }
    });
    let set_volume_state = state.clone();
    let set_volume = Arc::new(move |source: &Arc<HostImageSource>, value: f32| {
        if let Some(session) = get_session(&set_volume_state, source) {
            set_video_session_volume(&session, value);
        }
    });

    return HostVideoCapability {
        provider: state.provider.clone(),
        add_ended_listener: None,
        attach_stream: None,
        can_play_type,
        create_object_url: Some(create_object_url),
        create_video_element: None,
        get_current_time: Some(get_current_time),
        get_duration: Some(get_duration),
        get_height: Some(get_height),
        get_loop: Some(get_loop),
        get_muted: Some(get_muted),
        get_playback_rate: Some(get_playback_rate),
        get_volume: Some(get_volume),
        get_width: Some(get_width),
        is_ready: Some(is_ready),
        load_url: Some(load_url),
        pause: Some(pause),
        play: Some(play),
        release_element: Some(release_element),
        remove_ended_listener: None,
        revoke_object_url: Some(revoke_object_url),
        set_current_time: Some(set_current_time),
        set_loop: Some(set_loop),
        set_muted: Some(set_muted),
        set_playback_rate: Some(set_playback_rate),
        set_volume: Some(set_volume),
    };
}

fn create_session_source(
    state: &Arc<NativeVideoHostState>,
    decoded: DecodedVideo,
    muted: bool,
) -> Result<Arc<HostImageSource>, FlightError> {
    let session = Arc::new(
        create_video_session(decoded, muted, (state.now)())
            .ok_or_else(|| video_error("video decoder returned invalid frame storage"))?,
    );
    if get_video_session_width(&session) == 0 || get_video_session_height(&session) == 0 {
        return Err(video_error("video dimensions exceed the native frame extent"));
    }
    let frame_source = Arc::new(NativeVideoFrameSource {
        now: state.now.clone(),
        session: session.clone(),
    });
    let source = Arc::new((state.source_factory)(
        state.provider.clone(),
        frame_source,
    ));
    if !Arc::ptr_eq(&source.provider, &state.provider) {
        release_video_session(&session);
        return Err(video_error(
            "native video source factory returned a foreign provider",
        ));
    }
    if !register_session(state, &source, &session) {
        release_video_session(&session);
        return Err(video_error("native video host was destroyed during load"));
    }
    return Ok(source);
}

/// Creates one bounded Y4M video-only playback owner with its native HTTP and codec hosts. The
/// factory wraps each session in the external-image payload required by one renderer backend.
// flight-lint: allow(hidden-state) D5: the native playback owner injects one monotonic clock into every session it owns
pub fn create_native_video_host(
    object_url_backend: &'static str,
    source_factory: NativeVideoSourceFactory,
) -> NativeVideoHost {
    let codec_options = create_video_codecs_host_options();
    let mut net_options = create_net_host_options();
    net_options.max_response_bytes = codec_options.max_encoded_bytes;
    let net = create_net_host(Some(&net_options));
    let codecs = create_video_codecs_host(Some(&codec_options))
        .expect("default video codec limits are valid");
    let state = Arc::new(NativeVideoHostState {
        alive: AtomicBool::new(true),
        max_encoded_bytes: codec_options.max_encoded_bytes,
        now: Arc::new(Instant::now),
        object_url_backend,
        object_url_namespace: NEXT_NATIVE_VIDEO_OBJECT_URL_NAMESPACE.fetch_add(1, Ordering::Relaxed),
        object_urls: Mutex::new(NativeVideoObjectUrls {
            blobs: Default::default(),
            next_id: 1,
        }),
        provider: Arc::new(NativeVideoHostProvider),
        sessions: Mutex::new(Default::default()),
        source_factory,
    });
    let capability = create_capability(
        &state,
        get_net_host_capability(&net),
        get_video_codecs_host_decode_capabilities(&codecs),
    );
    return NativeVideoHost {
        capability,
        codecs,
        net,
        state,
    };
}

/// Copies bytes into a readable Blob accepted by this owner's bounded object-URL path. Oversized
/// input and calls after owner destruction are refused before allocating Blob storage.
pub fn create_native_video_blob(
    host: &NativeVideoHost,
    mime_type: &str,
    bytes: &[u8],
) -> Option<Arc<Blob>> {
    if !host.state.alive.load(Ordering::Acquire)
        || bytes.len() > host.state.max_encoded_bytes
    {
        return None;
    }
    let size = bytes.len();
    let buffer = create_array_buffer_from_bytes(bytes.to_vec().into_boxed_slice());
    if !host.state.alive.load(Ordering::Acquire) {
        return None;
    }
    let reader: BlobArrayBufferReader = Arc::new(move || {
        let buffer = buffer.clone();
        return Box::pin(ready(Ok(buffer)));
    });
    return Some(create_blob(
        mime_type.to_string(),
        size,
        None,
        Some(reader),
    ));
}

fn decode_data_url(data: &str, max_encoded_bytes: usize) -> Result<Vec<u8>, FlightError> {
    let Some((metadata, encoded)) = data.split_once(',') else {
        return Err(video_error("video data URL is malformed"));
    };
    let mut parts = metadata.split(';');
    let mime_type = parts.next().unwrap_or("");
    if !is_y4m_mime_type(mime_type)
        || !parts.any(|part| part.eq_ignore_ascii_case("base64"))
    {
        return Err(video_error(
            "native video host accepts base64 video/x-yuv4mpeg data URLs",
        ));
    }
    let max_base64_bytes = max_encoded_bytes
        .checked_add(2)
        .and_then(|value| value.checked_div(3))
        .and_then(|value| value.checked_mul(4))
        .ok_or_else(|| video_error("native video encoded-byte limit overflows"))?;
    if encoded.len() > max_base64_bytes {
        return Err(video_error("native video input exceeds the host limit"));
    }
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .map_err(|_| video_error("video data URL has invalid base64"))?;
    if bytes.len() > max_encoded_bytes {
        return Err(video_error("native video input exceeds the host limit"));
    }
    return Ok(bytes);
}

async fn decode_video(
    capabilities: &HostVideoDecodeCapabilities,
    bytes: Vec<u8>,
    signal: Option<AbortSignal>,
) -> Result<DecodedVideo, FlightError> {
    let Some(slot) = capabilities.y4m.as_ref() else {
        return Err(video_error("native Y4M decoder is unavailable"));
    };
    return (slot.decode)(
        bytes,
        signal.unwrap_or_else(|| create_abort_controller().signal),
    )
        .await
        .ok_or_else(|| video_error("native Y4M decode failed or was aborted"));
}

/// Invalidates retained callbacks, releases every live decoded session exactly once, and then
/// destroys the nested network and codec owners.
pub fn destroy_native_video_host(host: &mut NativeVideoHost) {
    if host.state.alive.swap(false, Ordering::AcqRel) {
        host.state.object_urls.lock().unwrap().blobs.clear();
        let sessions = {
            let mut sessions = host.state.sessions.lock().unwrap();
            std::mem::take(&mut *sessions)
        };
        for session in sessions
            .into_iter()
            .filter_map(|entry| entry.session.upgrade())
        {
            release_video_session(&session);
        }
        destroy_net_host(&mut host.net);
        dispose_video_codecs_host(&mut host.codecs);
    }
}

fn get_session(
    state: &NativeVideoHostState,
    source: &Arc<HostImageSource>,
) -> Option<Arc<NativeVideoSession>> {
    if !state.alive.load(Ordering::Acquire)
        || !Arc::ptr_eq(&state.provider, &source.provider)
    {
        return None;
    }
    return state.sessions.lock().unwrap().iter().find_map(|entry| {
        let registered_source = entry.source.upgrade()?;
        if !Arc::ptr_eq(&registered_source, source) {
            return None;
        }
        return entry
            .session
            .upgrade()
            .filter(|session| !is_video_session_released(session));
    });
}

/// The Y4M playback capability borrowed from the live owner.
pub fn get_native_video_host_capability(host: &NativeVideoHost) -> &HostVideoCapability {
    return &host.capability;
}

/// The provider identity shared by the capability and all elements it creates.
pub fn get_native_video_host_provider(host: &NativeVideoHost) -> &ProviderRef {
    return &host.state.provider;
}

/// Whether the owner, its retained callbacks and all decoded sessions have been invalidated.
pub fn is_native_video_host_destroyed(host: &NativeVideoHost) -> bool {
    return !host.state.alive.load(Ordering::Acquire);
}

/// Selects a session time when the source is live and belongs to this owner.
// flight-lint: allow(f64) D1: host video current time is canonical JS-number seconds
pub fn set_native_video_host_current_time(
    host: &NativeVideoHost,
    source: &Arc<HostImageSource>,
    value: f64,
) -> bool {
    if !value.is_finite() {
        return false;
    }
    let Some(session) = get_session(&host.state, source) else {
        return false;
    };
    set_video_session_current_time(&session, value, (host.state.now)());
    return true;
}

/// The current decoded frame height, or zero after release.
pub fn get_native_video_frame_source_height(source: &NativeVideoFrameSource) -> u32 {
    return get_video_session_height(&source.session);
}

/// The current decoded frame width, or zero after release.
pub fn get_native_video_frame_source_width(source: &NativeVideoFrameSource) -> u32 {
    return get_video_session_width(&source.session);
}

/// Whether decoded frame storage remains live.
pub fn is_native_video_frame_source_ready(source: &NativeVideoFrameSource) -> bool {
    return is_video_session_ready(&source.session);
}

/// Visits one current RGBA8 frame while the decoded storage is read-locked. The borrowed bytes
/// cannot escape this call; release waits for an active visit and all later visits refuse work.
/// The visitor must not call back into this video host or source while the visit is active.
pub fn with_native_video_frame_source_rgba8_frame(
    source: &NativeVideoFrameSource,
    visitor: &mut dyn FnMut(u32, u32, &[u8]),
) -> bool {
    let Some(frame_index) =
        get_video_session_current_frame_index(&source.session, (source.now)())
    else {
        return false;
    };
    let decoded = source.session.decoded.read().unwrap();
    let Some(decoded) = decoded.as_ref() else {
        return false;
    };
    let Ok(width) = u32::try_from(decoded.width) else {
        return false;
    };
    let Ok(height) = u32::try_from(decoded.height) else {
        return false;
    };
    let Some(frame) = decoded.frames.get(frame_index) else {
        return false;
    };
    visitor(width, height, &frame.data);
    return true;
}

fn is_y4m_mime_type(mime_type: &str) -> bool {
    return mime_type
        .split(';')
        .next()
        .is_some_and(|value| value.trim().eq_ignore_ascii_case("video/x-yuv4mpeg"));
}

async fn load_encoded_video(
    state: &NativeVideoHostState,
    net: &HostNetCapability,
    url: &str,
    signal: Option<AbortSignal>,
) -> Result<Vec<u8>, FlightError> {
    if signal.as_ref().is_some_and(is_abort_signal_aborted) {
        return Err(video_error("native video load was aborted"));
    }
    if let Some(data) = url.strip_prefix("data:") {
        return decode_data_url(data, state.max_encoded_bytes);
    }
    if url.starts_with("blob:") {
        let blob = state.object_urls.lock().unwrap().blobs.get(url).cloned();
        let Some(blob) = blob else {
            return Err(video_error("native video Blob URL is revoked or foreign"));
        };
        return load_blob_video(state, &blob, signal).await;
    }
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return Err(video_error(
            "native video host accepts only HTTP(S) and Y4M data URLs",
        ));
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
        .map_err(|_| video_error("native video request was rejected"))?;
    if !state.alive.load(Ordering::Acquire) {
        return Err(video_error("native video host was destroyed during request"));
    }
    let response = response.read().unwrap();
    if !response.ok {
        return Err(video_error("native video request failed"));
    }
    let Some(NetResponseBody::Buffer(buffer)) = response.body.as_ref() else {
        return Err(video_error("native video request did not return bytes"));
    };
    let storage = get_array_buffer_storage(buffer);
    let storage = storage.read().unwrap();
    if storage.len() > state.max_encoded_bytes {
        return Err(video_error("native video input exceeds the host limit"));
    }
    let bytes = storage.to_vec();
    if !bytes.starts_with(b"YUV4MPEG2 ") {
        return Err(video_error("native video response is not Y4M"));
    }
    return Ok(bytes);
}

async fn load_blob_video(
    state: &NativeVideoHostState,
    blob: &Blob,
    signal: Option<AbortSignal>,
) -> Result<Vec<u8>, FlightError> {
    if blob.size > state.max_encoded_bytes {
        return Err(video_error("native video Blob exceeds the host limit"));
    }
    if !is_y4m_mime_type(&blob.mime_type) {
        return Err(video_error("native video Blob is not video/x-yuv4mpeg"));
    }
    let buffer = read_blob_array_buffer(blob)
        .await
        .map_err(|_| video_error("native video Blob is not readable"))?;
    if !state.alive.load(Ordering::Acquire) {
        return Err(video_error("native video host was destroyed during Blob read"));
    }
    if signal.as_ref().is_some_and(is_abort_signal_aborted) {
        return Err(video_error("native video load was aborted"));
    }
    let storage = get_array_buffer_storage(&buffer);
    let storage = storage.read().unwrap();
    if storage.len() != blob.size {
        return Err(video_error("native video Blob size does not match its bytes"));
    }
    if storage.len() > state.max_encoded_bytes {
        return Err(video_error("native video input exceeds the host limit"));
    }
    let bytes = storage.to_vec();
    if !bytes.starts_with(b"YUV4MPEG2 ") {
        return Err(video_error("native video Blob is not Y4M"));
    }
    return Ok(bytes);
}

fn register_blob_object_url(state: &NativeVideoHostState, blob: &Arc<Blob>) -> String {
    if !state.alive.load(Ordering::Acquire) {
        return String::new();
    }
    let mut object_urls = state.object_urls.lock().unwrap();
    if !state.alive.load(Ordering::Acquire) {
        return String::new();
    }
    let Some(next_id) = object_urls.next_id.checked_add(1) else {
        return String::new();
    };
    let id = object_urls.next_id;
    object_urls.next_id = next_id;
    let url = format!(
        "blob:flight-{}-video/{}/{id}",
        state.object_url_backend, state.object_url_namespace
    );
    object_urls.blobs.insert(url.clone(), blob.clone());
    return url;
}

fn revoke_blob_object_url(state: &NativeVideoHostState, url: &str) {
    state.object_urls.lock().unwrap().blobs.remove(url);
}

fn register_session(
    state: &NativeVideoHostState,
    source: &Arc<HostImageSource>,
    session: &Arc<NativeVideoSession>,
) -> bool {
    let mut sessions = state.sessions.lock().unwrap();
    if !state.alive.load(Ordering::Acquire) {
        return false;
    }
    sessions.retain(|entry| entry.source.strong_count() > 0 || entry.session.strong_count() > 0);
    sessions.push(NativeVideoSessionEntry {
        session: Arc::downgrade(session),
        source: Arc::downgrade(source),
    });
    return true;
}

fn release_session(state: &NativeVideoHostState, source: &Arc<HostImageSource>) {
    if !Arc::ptr_eq(&state.provider, &source.provider) {
        return;
    }
    let session = {
        let mut sessions = state.sessions.lock().unwrap();
        let Some(index) = sessions.iter().position(|entry| {
            return entry
                .source
                .upgrade()
                .is_some_and(|registered| Arc::ptr_eq(&registered, source));
        }) else {
            return;
        };
        sessions.swap_remove(index).session.upgrade()
    };
    if let Some(session) = session {
        release_video_session(&session);
    }
}

fn video_error(message: &str) -> FlightError {
    return FlightError {
        kind: FlightErrorKind::Error,
        message: message.to_string(),
    };
}

impl Drop for NativeVideoHost {
    fn drop(&mut self) {
        destroy_native_video_host(self);
    }
}
