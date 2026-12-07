use std::collections::{HashMap, VecDeque};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use flight_bitmap::HostBitmapReadbackCapability;
use flight_font::HostGlyphRasterizerCapability;
use flight_host::ProviderRef;
use flight_image::{HostImageCapability, ImageResolverState};
use flight_surface::{HostCanvasCapabilities, HostCanvasCapability};
use flight_textshaper::{HostTextShaperCapabilities, HostTextShaperCapability};

/// A native canvas host: the owner of the Canvas 2D capability it lends. It holds no OS resource,
/// so dropping it is its whole teardown; surfaces it created keep their own pixels until destroyed.
pub struct NativeCanvasHost {
    pub(crate) capabilities: HostCanvasCapabilities,
    pub(crate) context: HostCanvasCapability,
    // The rasterizer its canvases draw text with, also lent to the text shapers it makes.
    pub(crate) glyphs: Option<HostGlyphRasterizerCapability>,
}

/// A text shaper that measures with a private native canvas: the owner of the text-shaper
/// capability it lends and of the advances it has cached.
pub struct NativeCanvasTextShaper {
    pub(crate) cache: Arc<Mutex<NativeCanvasTextShaperCache>>,
    pub(crate) capabilities: HostTextShaperCapabilities,
    pub(crate) shaper: HostTextShaperCapability,
}

// Measured advances keyed by font string, letter spacing and text, evicted oldest-inserted first.
#[derive(Default)]
pub(crate) struct NativeCanvasTextShaperCache {
    pub(crate) advances: HashMap<String, f32>,
    pub(crate) order: VecDeque<String>,
}

/// A native canvas image host: the owner of the image and bitmap readback capabilities it lends,
/// whose images are native canvas images.
pub struct NativeCanvasImageHost {
    pub(crate) alive: Arc<AtomicBool>,
    pub(crate) capability: HostImageCapability,
    pub(crate) readback: HostBitmapReadbackCapability,
    pub(crate) resolver: ImageResolverState,
}

// What the image host's callbacks share: the canvas provider its images carry and the resolver
// state that measures them.
pub(crate) struct NativeCanvasImageHostImages {
    pub(crate) provider: ProviderRef,
    pub(crate) resolver: ImageResolverState,
}
