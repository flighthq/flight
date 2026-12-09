use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use flight_image::HostImageCapability;

/// A GL image owner whose surface images are live native canvas surfaces. Its capability is
/// borrowed from the live owner; callbacks retained past destruction fail closed.
pub struct GlCanvasImageHost {
    pub(crate) alive: Arc<AtomicBool>,
    pub(crate) capability: HostImageCapability,
}
