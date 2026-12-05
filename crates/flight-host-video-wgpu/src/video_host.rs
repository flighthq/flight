use std::future::ready;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::Instant;

use base64::Engine;
use flight_buffer::get_array_buffer_storage;
use flight_entity::{FlightError, FlightErrorKind};
use flight_host::{HostImageSource, ProviderRef};
use flight_host_net::{
    create_net_host, destroy_net_host, get_net_host_capability,
};
use flight_host_video_codecs::{
    create_video_codecs_host, dispose_video_codecs_host,
    get_video_codecs_host_decode_capabilities,
};
use flight_net::{
    HostNetCapability, NetCredentials, NetRedirect, NetRequest, NetRequestOptions, NetResponseBody,
    NetResponseType,
};
use flight_render_wgpu::{WgpuExternalImageSource, create_wgpu_external_host_image_source};
use flight_stream::{AbortSignal, create_abort_controller, is_abort_signal_aborted};
use flight_video::{HostVideoCapability, VideoResourceLoadOptions};
use flight_video_codec::{DecodedVideo, HostVideoDecodeCapabilities};

use crate::playback_session::{
    create_video_session, get_video_session_current_time, get_video_session_duration,
    get_video_session_height, get_video_session_looped, get_video_session_muted,
    get_video_session_playback_rate, get_video_session_volume, get_video_session_width,
    is_video_session_ready, is_video_session_released, pause_video_session, play_video_session,
    release_video_session, set_video_session_current_time, set_video_session_looped,
    set_video_session_muted, set_video_session_playback_rate, set_video_session_volume,
};
use crate::types::{WgpuVideoHost, WgpuVideoHostState, WgpuVideoSession, source_key};
use crate::video_source::WgpuVideoExternalSource;

struct WgpuVideoHostProvider;

// flight-lint: allow(f64) D1: HostVideoCapability current time and duration are canonical JS-number seconds
fn create_capability(
    state: &Arc<WgpuVideoHostState>,
    net: &HostNetCapability,
    decode: &HostVideoDecodeCapabilities,
) -> HostVideoCapability {
    let can_play_state = state.clone();
    let can_play_type = Arc::new(move |mime_type: &str| {
        return can_play_state.alive.load(Ordering::Acquire) && is_y4m_mime_type(mime_type);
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
                    return Err(video_error("WGPU video host has been destroyed"));
                }
                let bytes = load_encoded_video(&state, &net, &url, signal.clone()).await?;
                let decoded = decode_video(&decode, bytes, signal).await?;
                if !state.alive.load(Ordering::Acquire) {
                    return Err(video_error("WGPU video host was destroyed during load"));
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
        create_object_url: None,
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
        revoke_object_url: None,
        set_current_time: Some(set_current_time),
        set_loop: Some(set_loop),
        set_muted: Some(set_muted),
        set_playback_rate: Some(set_playback_rate),
        set_volume: Some(set_volume),
    };
}

fn create_session_source(
    state: &Arc<WgpuVideoHostState>,
    decoded: DecodedVideo,
    muted: bool,
) -> Result<Arc<HostImageSource>, FlightError> {
    let session = Arc::new(
        create_video_session(decoded, muted, (state.now)())
            .ok_or_else(|| video_error("video decoder returned invalid frame storage"))?,
    );
    if get_video_session_width(&session) == 0 || get_video_session_height(&session) == 0 {
        return Err(video_error("video dimensions exceed the WGPU extent"));
    }
    let external: Arc<dyn WgpuExternalImageSource> = Arc::new(WgpuVideoExternalSource {
        now: state.now.clone(),
        session: session.clone(),
    });
    let source = Arc::new(create_wgpu_external_host_image_source(
        state.provider.clone(),
        external,
    ));
    if !register_session(state, &source, &session) {
        release_video_session(&session);
        return Err(video_error("WGPU video host was destroyed during load"));
    }
    return Ok(source);
}

/// Creates one bounded Y4M video-only playback owner with its native HTTP and codec hosts.
// flight-lint: allow(hidden-state) D5: the native playback owner injects one monotonic clock into every session it owns
pub fn create_wgpu_video_host() -> WgpuVideoHost {
    let net = create_net_host(None);
    let codecs = create_video_codecs_host(None).expect("default video codec limits are valid");
    let state = Arc::new(WgpuVideoHostState {
        alive: AtomicBool::new(true),
        now: Arc::new(Instant::now),
        provider: Arc::new(WgpuVideoHostProvider),
        sessions: Mutex::new(Default::default()),
    });
    let capability = create_capability(
        &state,
        get_net_host_capability(&net),
        get_video_codecs_host_decode_capabilities(&codecs),
    );
    return WgpuVideoHost {
        capability,
        codecs,
        net,
        state,
    };
}

fn decode_data_url(data: &str) -> Result<Vec<u8>, FlightError> {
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
    return base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .map_err(|_| video_error("video data URL has invalid base64"));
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
pub fn destroy_wgpu_video_host(host: &mut WgpuVideoHost) {
    if host.state.alive.swap(false, Ordering::AcqRel) {
        let sessions = {
            let mut sessions = host.state.sessions.lock().unwrap();
            std::mem::take(&mut *sessions)
        };
        for session in sessions.into_values().filter_map(|session| session.upgrade()) {
            release_video_session(&session);
        }
        destroy_net_host(&mut host.net);
        dispose_video_codecs_host(&mut host.codecs);
    }
}

fn get_session(
    state: &WgpuVideoHostState,
    source: &Arc<HostImageSource>,
) -> Option<Arc<WgpuVideoSession>> {
    if !state.alive.load(Ordering::Acquire)
        || !Arc::ptr_eq(&state.provider, &source.provider)
    {
        return None;
    }
    return state
        .sessions
        .lock()
        .unwrap()
        .get(&source_key(source))
        .and_then(|session| session.upgrade())
        .filter(|session| !is_video_session_released(session));
}

/// The Y4M playback capability borrowed from the live owner.
pub fn get_wgpu_video_host_capability(host: &WgpuVideoHost) -> &HostVideoCapability {
    return &host.capability;
}

/// The provider identity shared by the capability and all elements it creates.
pub fn get_wgpu_video_host_provider(host: &WgpuVideoHost) -> &ProviderRef {
    return &host.state.provider;
}

/// Whether the owner, its retained callbacks and all decoded sessions have been invalidated.
pub fn is_wgpu_video_host_destroyed(host: &WgpuVideoHost) -> bool {
    return !host.state.alive.load(Ordering::Acquire);
}

fn is_y4m_mime_type(mime_type: &str) -> bool {
    return mime_type
        .split(';')
        .next()
        .is_some_and(|value| value.trim().eq_ignore_ascii_case("video/x-yuv4mpeg"));
}

async fn load_encoded_video(
    state: &WgpuVideoHostState,
    net: &HostNetCapability,
    url: &str,
    signal: Option<AbortSignal>,
) -> Result<Vec<u8>, FlightError> {
    if signal.as_ref().is_some_and(is_abort_signal_aborted) {
        return Err(video_error("native video load was aborted"));
    }
    if let Some(data) = url.strip_prefix("data:") {
        return decode_data_url(data);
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
        return Err(video_error("WGPU video host was destroyed during request"));
    }
    let response = response.read().unwrap();
    if !response.ok {
        return Err(video_error("native video request failed"));
    }
    let Some(NetResponseBody::Buffer(buffer)) = response.body.as_ref() else {
        return Err(video_error("native video request did not return bytes"));
    };
    let bytes = get_array_buffer_storage(buffer).read().unwrap().to_vec();
    if !bytes.starts_with(b"YUV4MPEG2 ") {
        return Err(video_error("native video response is not Y4M"));
    }
    return Ok(bytes);
}

fn register_session(
    state: &WgpuVideoHostState,
    source: &Arc<HostImageSource>,
    session: &Arc<WgpuVideoSession>,
) -> bool {
    let mut sessions = state.sessions.lock().unwrap();
    if !state.alive.load(Ordering::Acquire) {
        return false;
    }
    sessions.retain(|_, value| value.strong_count() > 0);
    sessions.insert(source_key(source), Arc::downgrade(session));
    return true;
}

fn release_session(state: &WgpuVideoHostState, source: &Arc<HostImageSource>) {
    if !Arc::ptr_eq(&state.provider, &source.provider) {
        return;
    }
    let session = state
        .sessions
        .lock()
        .unwrap()
        .remove(&source_key(source))
        .and_then(|session| session.upgrade());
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

impl Drop for WgpuVideoHost {
    fn drop(&mut self) {
        destroy_wgpu_video_host(self);
    }
}
