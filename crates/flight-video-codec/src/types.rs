//! flight-compiler: rust-only

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use flight_host::ProviderRef;
use flight_stream::AbortSignal;

/// One decoded straight-alpha RGBA8 video frame in row-major order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecodedVideoFrame {
    pub data: Box<[u8]>,
}

/// Fixed decoded video metadata and frames. `frame_rate_num / frame_rate_den` is frames per second;
/// every frame has exactly `width * height * 4` bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecodedVideo {
    pub frame_rate_den: u32,
    pub frame_rate_num: u32,
    pub frames: Box<[DecodedVideoFrame]>,
    pub height: usize,
    pub width: usize,
}

/// Boxed, Send future returned by a video decode capability.
pub type VideoDecodeFuture = Pin<Box<dyn Future<Output = Option<DecodedVideo>> + Send>>;

/// One native video format decode slot. Inputs are owned so the returned future is `'static`.
#[derive(Clone)]
pub struct HostVideoDecodeFormatCapability {
    pub decode: Arc<dyn Fn(Vec<u8>, AbortSignal) -> VideoDecodeFuture + Send + Sync>,
    pub provider: ProviderRef,
}

/// Native video decode formats currently modeled by the renderer-neutral contract.
#[derive(Clone, Default)]
pub struct HostVideoDecodeCapabilities {
    pub y4m: Option<HostVideoDecodeFormatCapability>,
}
