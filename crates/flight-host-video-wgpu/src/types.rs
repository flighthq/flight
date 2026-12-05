use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU32};
use std::sync::{Arc, Mutex, RwLock, Weak};
use std::time::Instant;

use flight_host::{HostImageSource, ProviderRef};
use flight_host_net::NetHost;
use flight_host_video_codecs::VideoCodecsHost;
use flight_video::HostVideoCapability;
use flight_video_codec::DecodedVideo;

/// A WGPU-only native Y4M playback owner. The capability is borrowed; retained callbacks share the
/// owner's liveness and refuse work after destruction.
pub struct WgpuVideoHost {
    pub(crate) capability: HostVideoCapability,
    pub(crate) codecs: VideoCodecsHost,
    pub(crate) net: NetHost,
    pub(crate) state: Arc<WgpuVideoHostState>,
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

pub(crate) struct WgpuVideoHostState {
    pub(crate) alive: AtomicBool,
    pub(crate) now: Arc<dyn Fn() -> Instant + Send + Sync>,
    pub(crate) provider: ProviderRef,
    pub(crate) sessions: Mutex<BTreeMap<usize, Weak<WgpuVideoSession>>>,
}

pub(crate) struct WgpuVideoSession {
    pub(crate) decoded: RwLock<Option<DecodedVideo>>,
    pub(crate) playback: Mutex<VideoPlaybackState>,
    pub(crate) release_count: AtomicU32,
    pub(crate) released: AtomicBool,
}

pub(crate) fn source_key(source: &Arc<HostImageSource>) -> usize {
    return Arc::as_ptr(source) as usize;
}
