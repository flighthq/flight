use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU32};
use std::sync::{Arc, Mutex, RwLock, Weak};
use std::time::Instant;

use flight_buffer::Blob;
use flight_host::{HostImageSource, ProviderRef};
use flight_host_net::NetHost;
use flight_host_video_codecs::VideoCodecsHost;
use flight_video::HostVideoCapability;
use flight_video_codec::VideoStreamLimits;

/// Creates the backend payload carried by one native video `HostImageSource`.
pub type NativeVideoSourceFactory =
    Arc<dyn Fn(ProviderRef, Arc<NativeVideoFrameSource>) -> HostImageSource + Send + Sync>;

/// A native video playback owner. The capability is borrowed; retained callbacks share the owner's
/// liveness and refuse work after destruction.
pub struct NativeVideoHost {
    pub(crate) capability: HostVideoCapability,
    pub(crate) codecs: VideoCodecsHost,
    pub(crate) net: NetHost,
    pub(crate) state: Arc<NativeVideoHostState>,
}

// flight-lint: allow(f64) D1: host video current time and duration are canonical JS-number seconds
pub(crate) struct VideoPlaybackState {
    pub(crate) current_time: f64,
    pub(crate) looped: bool,
    pub(crate) muted: bool,
    pub(crate) playback_rate: f32,
    pub(crate) playing: bool,
    pub(crate) started_at: Instant,
    pub(crate) started_time: f64,
    pub(crate) volume: f32,
}

pub(crate) struct NativeVideoHostState {
    pub(crate) alive: AtomicBool,
    pub(crate) max_decoded_bytes: usize,
    pub(crate) max_encoded_bytes: usize,
    pub(crate) now: Arc<dyn Fn() -> Instant + Send + Sync>,
    pub(crate) object_url_backend: &'static str,
    pub(crate) object_url_namespace: u64,
    pub(crate) object_urls: Mutex<NativeVideoObjectUrls>,
    pub(crate) provider: ProviderRef,
    pub(crate) sessions: Mutex<Vec<NativeVideoSessionEntry>>,
    pub(crate) source_factory: NativeVideoSourceFactory,
    pub(crate) stream_limits: VideoStreamLimits,
}

pub(crate) struct NativeVideoObjectUrls {
    pub(crate) blobs: BTreeMap<String, Arc<Blob>>,
    pub(crate) next_id: u64,
}

pub(crate) struct NativeVideoSessionEntry {
    pub(crate) session: Weak<NativeVideoSession>,
    pub(crate) source: Weak<HostImageSource>,
}

pub(crate) struct NativeVideoSession {
    pub(crate) decoded: RwLock<Option<NativeVideoTimeline>>,
    pub(crate) playback: Mutex<VideoPlaybackState>,
    pub(crate) release_count: AtomicU32,
    pub(crate) released: AtomicBool,
}

// One decoded RGBA8 frame shown from `start` seconds until the next frame's start.
// flight-lint: allow(f64) D1: frame start times are canonical JS-number seconds on the host video clock
pub(crate) struct NativeVideoTimedFrame {
    pub(crate) data: Box<[u8]>,
    pub(crate) height: usize,
    pub(crate) start: f64,
    pub(crate) width: usize,
}

// Every decoded frame of one session in presentation order. A Y4M timeline keeps its exact frame
// rate so frame selection stays `floor(time * rate)`; a stream timeline selects by start time.
// flight-lint: allow(f64) D1: the timeline duration is canonical JS-number seconds
pub(crate) struct NativeVideoTimeline {
    pub(crate) duration: f64,
    pub(crate) fixed_rate: Option<(u32, u32)>,
    pub(crate) frames: Box<[NativeVideoTimedFrame]>,
}

/// One decoded playback session lent to a backend through synchronous frame visits.
pub struct NativeVideoFrameSource {
    pub(crate) now: Arc<dyn Fn() -> Instant + Send + Sync>,
    pub(crate) session: Arc<NativeVideoSession>,
}
